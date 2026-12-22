//! Keep one accepted world operating across storage congestion and real cargo
//! replenishment. The outbound stock is an uncertified physical intermediate;
//! this fixture neither issues product coverage nor records a commercial sale.
#[allow(dead_code)]
#[path = "plant_dispatch.rs"]
mod plant;

#[allow(
    unused_imports,
    reason = "files that include this one by path use the rest"
)]
pub use plant::{
    Controls, DISTILLATE, ExampleError, FG_PER_GRAM, H2, HEAVY, HOUR_NS, Materials,
    N2, NAPHTHA, StorageLimits, id, port, tank,
};
use forl_flowsheet::network::{Digest32, Encoder, SimTimeNs, StreamInventory};
use forl_flowsheet::FlowsheetSequence;
use forl_tankage::{DrawFraction, ReferenceKind, SegClassId, Tank, TankContents, TankId, TankService};
use forl_world::{
    BoundaryContext, BoundaryDestination, BoundaryDraw, BoundaryError, BoundaryOperation,
    BoundaryResult, OperationalState, SettlementError, SettlementResult, TankArrival,
};
use std::collections::BTreeMap;

pub const PRODUCT_CAPACITY_FG: u128 = 700 * FG_PER_GRAM;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub lift_intermediates: bool,
    pub arriving_oil_umol: i64,
    pub arriving_hydrogen_umol: i64,
}
impl Default for Settings {
    fn default() -> Self {
        Self { lift_intermediates: true, arriving_oil_umol: 2_000_000,
            arriving_hydrogen_umol: 7_500_000 }
    }
}

/// An owned view of the complete accepted checkpoint; it borrows no materials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub tanks: BTreeMap<TankId, Tank>,
    pub process: FlowsheetSequence,
    pub digest: Digest32,
    pub head: Digest32,
}
impl Checkpoint {
    pub fn inventories(&self) -> Vec<&StreamInventory> {
        self.tanks.values().map(Tank::inventory)
            .chain(self.process.state().holdups.values().flatten().map(|h|&h.inventory))
            .collect()
    }
}
fn checkpoint(state: &OperationalState<'_>) -> Checkpoint {
    Checkpoint { tanks: state.farm().tanks().clone(), process: state.process_sequence().clone(),
        digest: state.digest(), head: state.head() }
}

#[allow(
    clippy::large_enum_variant,
    reason = "a value lives for one step; boxing would only add an allocation"
)]
#[derive(Debug)]
pub enum NextInterval {
    Accepted(SettlementResult),
    Refused(SettlementError<ExampleError>),
}
impl NextInterval {
    pub fn accepted(&self) -> bool { matches!(self,Self::Accepted(_)) }
}

#[derive(Debug)]
pub struct Season {
    pub opening: Checkpoint,
    pub first: SettlementResult,
    pub after_first: Checkpoint,
    pub capacity_refusal: SettlementError<ExampleError>,
    pub after_capacity_refusal: Checkpoint,
    pub arrivals: Vec<TankContents>,
    pub logistics: BoundaryResult,
    pub after_logistics: Checkpoint,
    pub replay_refusal: BoundaryError,
    pub after_replay_refusal: Checkpoint,
    pub next: NextInterval,
    pub closing: Checkpoint,
    pub digest: Digest32,
}

fn reference(label: &str) -> ReferenceKind { ReferenceKind::parse(label).unwrap() }
fn segregation(label: &str) -> SegClassId { SegClassId::parse(label).unwrap() }

/// The prepared process graph remains pinned while the boundary changes stocks.
fn logistics(
    state: &mut OperationalState<'_>, m: &Materials, operation: BoundaryOperation,
) -> Result<Result<BoundaryResult, BoundaryError>, SettlementError<ExampleError>> {
    plant::with_plant(m, Controls::default(), |graph, _| {
        Ok(state.settle_boundary(BoundaryContext {
            graph, layout: &m.layout, weights: &m.weights,
        }, operation))
    })
}

pub fn run_case(settings: Settings) -> Result<Season, String> {
    if !(0..=2_000_000).contains(&settings.arriving_oil_umol)
        || !(0..=10_000_000).contains(&settings.arriving_hydrogen_umol)
        || (!settings.lift_intermediates && settings.arriving_oil_umol == 0
            && settings.arriving_hydrogen_umol == 0)
    {
        return Err("expected oil in [0,2000000], H2 in [0,10000000], and at least one boundary movement".into());
    }
    let m = Materials::new();
    let mut state = plant::load(&m, StorageLimits {
        product_capacity_fg: PRODUCT_CAPACITY_FG, ..StorageLimits::default()
    });
    let opening = checkpoint(&state);
    let first = plant::settle(&mut state, &m, SimTimeNs(0), SimTimeNs(HOUR_NS),
        DrawFraction::new(1,3).unwrap(), Controls::default())
        .map_err(|e|format!("first interval: {e:?}"))?;
    let after_first = checkpoint(&state);

    // Another complete two-mol oil charge would add 514 g to an existing 514 g,
    // exceeding the real 700 g intermediate-stock envelope. The failed attempt
    // must leave every tank, process holdup, coverage allowance and cursor intact.
    let capacity_refusal = match plant::settle(&mut state, &m, SimTimeNs(HOUR_NS),
        SimTimeNs(3*HOUR_NS), DrawFraction::new(1,2).unwrap(), Controls::default())
    {
        Err(error) => error,
        Ok(_) => return Err("fixture expected a real intermediate-capacity refusal".into()),
    };
    let after_capacity_refusal = checkpoint(&state);
    if after_capacity_refusal != after_first {
        return Err("refused process interval changed accepted physical state".into());
    }

    let mut operation = BoundaryOperation {
        at: state.now(), expected_head: state.head(), receipts: Vec::new(), draws: Vec::new(),
    };
    if settings.lift_intermediates {
        if state.farm().tank(&tank(3)).unwrap().spec().service != TankService::Intermediate {
            return Err("fixture export requires an explicitly intermediate-service tank".into());
        }
        operation.draws.push(BoundaryDraw {
            id: reference("intermediate-lift"), source: tank(3), fraction: DrawFraction::new(1,0).unwrap(),
            required_spec: None, destination: BoundaryDestination::Export,
        });
    }
    if settings.arriving_oil_umol > 0 {
        operation.receipts.push(TankArrival {
            id: reference("oil-cargo"), tank: tank(1), segregation: segregation("feed"),
            contents: TankContents::plain(m.oil(settings.arriving_oil_umol)),
        });
    }
    if settings.arriving_hydrogen_umol > 0 {
        operation.receipts.push(TankArrival {
            id: reference("hydrogen-cargo"), tank: tank(2), segregation: segregation("hydrogen"),
            contents: TankContents::plain(m.gas(settings.arriving_hydrogen_umol)),
        });
    }
    let arrivals = operation.receipts.iter().map(|r|r.contents.clone()).collect();
    let retry = operation.clone();
    let logistics = logistics(&mut state,&m,operation)
        .map_err(|e|format!("boundary context: {e:?}"))?
        .map_err(|e|format!("physical cargo/lift: {e:?}"))?;
    let after_logistics = checkpoint(&state);
    let replay_refusal = match self::logistics(&mut state,&m,retry)
        .map_err(|e|format!("retry context: {e:?}"))?
    {
        Err(error) => error,
        Ok(_) => return Err("same cargo/lift request was accepted twice".into()),
    };
    let after_replay_refusal = checkpoint(&state);
    if after_replay_refusal != after_logistics {
        return Err("stale boundary retry changed accepted physical state".into());
    }

    if state.farm().tank(&tank(1)).unwrap().spec().service != TankService::Intermediate {
        return Err("fixture replenished process feed must be Intermediate service".into());
    }
    // This is an internal charge from an Intermediate tank, not a Product lift.
    // Its old fixture-only feed coverage became stale on actual replenishment.
    // No replacement coverage is minted and no Product release check is bypassed.
    let next = match plant::settle_edited(&mut state,&m,SimTimeNs(HOUR_NS),SimTimeNs(3*HOUR_NS),
        DrawFraction::new(1,3).unwrap(),Controls::default(),|operation| {
            operation.charges.iter_mut().filter(|charge|charge.tank==tank(1))
                .for_each(|charge|charge.required_spec=None);
        })
    {
        Ok(result) => NextInterval::Accepted(result),
        Err(error) => NextInterval::Refused(error),
    };
    let closing = checkpoint(&state);
    if !next.accepted() && closing != after_logistics {
        return Err("refused replenished interval changed accepted physical state".into());
    }
    let mut bytes=Encoder::new();
    bytes.field(&[u8::from(settings.lift_intermediates)]);
    bytes.field(&settings.arriving_oil_umol.to_le_bytes());
    bytes.field(&settings.arriving_hydrogen_umol.to_le_bytes());
    for digest in [opening.digest,first.receipt.digest(),logistics.receipt.digest(),closing.digest,closing.head] {
        bytes.field(digest.as_bytes());
    }
    bytes.field(&[u8::from(next.accepted())]);
    if let NextInterval::Accepted(result)=&next {bytes.field(result.receipt.digest().as_bytes());}
    let digest=Digest32::of("forl.replenished-dispatch.development.v1",&bytes.into_bytes());
    Ok(Season {opening,first,after_first,capacity_refusal,after_capacity_refusal,arrivals,
        logistics,after_logistics,replay_refusal,after_replay_refusal,next,closing,digest})
}

fn main()->Result<(),String> {
    let args:Vec<_>=std::env::args().skip(1).collect();
    if args.len()>3 {return Err("expected [lift|hold] [arriving_oil_umol] [arriving_hydrogen_umol]".into());}
    let mut settings=Settings::default();
    if let Some(value)=args.first() {
        settings.lift_intermediates=match value.as_str() {
            "lift"=>true,"hold"=>false,_=>return Err("first argument must be lift or hold".into()),
        };
    }
    if let Some(value)=args.get(1) {settings.arriving_oil_umol=value.parse::<i64>().map_err(|e|e.to_string())?;}
    if let Some(value)=args.get(2) {settings.arriving_hydrogen_umol=value.parse::<i64>().map_err(|e|e.to_string())?;}
    let season=run_case(settings)?;
    println!("stage,process_intervals,now_ns,intermediate_stock_fg,feed_stock_fg,checkpoint");
    for (label,checkpoint) in [("opening",&season.opening),("first-production",&season.after_first),
        ("cargo-and-lift",&season.after_logistics),("closing",&season.closing)]
    {
        println!("{},{},{},{},{},{}",label,checkpoint.process.steps(),checkpoint.process.end().0,
            checkpoint.tanks[&tank(3)].mass_fg(),checkpoint.tanks[&tank(1)].mass_fg(),checkpoint.digest);
    }
    eprintln!("lane=synthetic gate_eligible=false exported_stock=uncertified-intermediate first_capacity_refusal={:?} replay_refused=true next_interval_accepted={} process_energy_residual_j={} receipt={}",
        season.capacity_refusal.refusal_code_with(ExampleError::refusal_code),season.next.accepted(),
        season.closing.process.totals().energy.residual_j,season.digest);
    if let NextInterval::Refused(error)=&season.next {eprintln!("next interval refusal: {error:?}");}
    Ok(())
}
