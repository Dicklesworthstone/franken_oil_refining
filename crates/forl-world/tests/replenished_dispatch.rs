//! Replenishment and storage relief across real accepted physical intervals.
#[allow(dead_code)]
#[path = "../examples/replenished_dispatch.rs"]
mod fixture;
use fixture::{
    DISTILLATE, FG_PER_GRAM, H2, HEAVY, HOUR_NS, N2, NAPHTHA, NextInterval,
    PRODUCT_CAPACITY_FG, Season, Settings, id, run_case, tank,
};
use forl_flowsheet::network::{MaterialAmount, SimTimeNs, StreamInventory, TraceAccount};
use forl_tankage::{ReferenceKind, TankError, TankService};
use forl_world::{BoundaryError, SettlementError, SettlementResult};

fn accepted(season: &Season)->&SettlementResult {
    match &season.next {
        NextInterval::Accepted(result)=>result,
        NextInterval::Refused(error)=>panic!("expected an accepted interval: {error:?}"),
    }
}

/// Formula projection independent of StreamInventory::elements, native
/// apportionment, reaction execution and the production boundary audit.
fn atoms(inventories:&[&StreamInventory])->([i128;119],i128) {
    let mut elements=[0i128;119]; let mut ash=0i128;
    for inventory in inventories {
        for (&component,amount) in inventory.rows() {
            match amount {
                MaterialAmount::Species {umol,carry_nmol}=>{
                    let nmol=i128::from(*umol)*1000+i128::from(*carry_nmol);
                    assert!(nmol>=0);
                    if component==H2 {elements[1]+=2*nmol;}
                    else if component==N2 {elements[7]+=2*nmol;}
                    else {panic!("unexpected gas component");}
                }
                MaterialAmount::Attributed {bulk_umol,ash_ug}=>{
                    assert!([HEAVY,NAPHTHA,DISTILLATE].contains(&component));
                    for (z,amount) in [6,1,16,7,8,28,23].into_iter().zip(bulk_umol) {
                        assert!(*amount>=0); elements[z]+=i128::from(*amount)*1000;
                    }
                    ash+=i128::from(*ash_ug);
                }
            }
        }
        for (&trace,&amount) in inventory.traces() {
            assert!(amount>=0); let amount=i128::from(amount);
            match trace {
                TraceAccount::OrganicChlorine(component)=>{
                    assert_eq!(component,HEAVY); elements[17]+=amount;
                }
                TraceAccount::SodiumChloride=>{elements[11]+=amount;elements[17]+=amount;}
                TraceAccount::Mercury=>elements[80]+=amount,
                _=>panic!("unexpected trace account"),
            }
        }
    }
    (elements,ash)
}
fn mass_fg(inventories:&[&StreamInventory])->i128 {
    let (elements,ash)=atoms(inventories);
    [(1,1_000_000i128),(6,12_000_000),(7,14_000_000),(8,16_000_000),
        (11,23_000_000),(16,32_000_000),(17,35_000_000),(23,51_000_000),
        (28,58_000_000),(80,200_000_000)].into_iter()
        .map(|(z,weight)|elements[z]*weight).sum::<i128>()+ash*1_000_000_000
}
fn whole_boundary(season:&Season)->(Vec<&StreamInventory>,Vec<&StreamInventory>) {
    let mut opening_and_arrivals=season.opening.inventories();
    opening_and_arrivals.extend(season.arrivals.iter().map(|c|c.inventory()));
    let mut closing_and_exports=season.closing.inventories();
    closing_and_exports.extend(season.logistics.exports.values().map(|c|c.inventory()));
    closing_and_exports.extend(season.first.exports.values().map(|s|&s.inventory));
    if let NextInterval::Accepted(result)=&season.next {
        closing_and_exports.extend(result.exports.values().map(|s|&s.inventory));
    }
    (opening_and_arrivals,closing_and_exports)
}

#[test]
fn actual_lift_and_replenishment_keep_one_world_operating() {
    let season=run_case(Settings::default()).unwrap();
    let next=accepted(&season);
    assert_eq!(season.after_first.tanks[&tank(3)].mass_fg(),514*FG_PER_GRAM);
    assert_eq!(season.after_logistics.tanks[&tank(3)].mass_fg(),0);
    assert_eq!(season.closing.tanks[&tank(3)].mass_fg(),514*FG_PER_GRAM);
    assert_eq!(season.logistics.exports.len(),1);
    let lifted=&season.logistics.exports[&ReferenceKind::parse("intermediate-lift").unwrap()];
    assert_eq!(mass_fg(&[lifted.inventory()]),514*FG_PER_GRAM as i128);
    assert_eq!(season.after_first.process.steps(),1);
    assert_eq!(season.after_logistics.process,season.after_first.process);
    assert_eq!(season.closing.process.steps(),2);
    assert_eq!(season.closing.process.end(),SimTimeNs(3*HOUR_NS));
    for result in [&season.first,next] {
        assert_eq!(result.flowsheet.units[&id("HCU")].reaction_extents[0].1.0,1_000_000);
        assert_eq!(result.flowsheet.units[&id("HCU")].reaction_extents[1].1.0,500_000);
        assert_eq!(result.flowsheet.receipt.energy.residual_j,0);
    }
    assert_eq!(season.logistics.receipt.previous(),season.first.receipt.digest());
    assert_eq!(next.receipt.previous(),season.logistics.receipt.digest());
    assert_eq!(season.closing.head,next.receipt.digest());
    assert_eq!(season.closing.process.graph_digest(),season.opening.process.graph_digest());
    assert_eq!(season.closing.process.kernel_digest(),season.opening.process.kernel_digest());
}

#[test]
fn capacity_and_replay_refusals_preserve_complete_accepted_checkpoints() {
    let season=run_case(Settings::default()).unwrap();
    assert!(matches!(&season.capacity_refusal,SettlementError::Tank {
        tank: failed,source:TankError::MaximumMassExceeded {actual_fg,maximum_fg,..}
    } if failed==&tank(3) && *actual_fg==1028*FG_PER_GRAM && *maximum_fg==PRODUCT_CAPACITY_FG));
    assert_eq!(season.after_capacity_refusal,season.after_first);
    assert!(matches!(&season.replay_refusal,BoundaryError::StaleHead {..}));
    assert_eq!(season.after_replay_refusal,season.after_logistics);
    assert_eq!(season.after_replay_refusal.process.end(),SimTimeNs(HOUR_NS));
    assert_eq!(season.after_replay_refusal.process.steps(),1);
}

#[test]
fn holding_intermediate_stock_blocks_next_production_despite_new_feed_arrivals() {
    let season=run_case(Settings {lift_intermediates:false,..Settings::default()}).unwrap();
    assert!(season.logistics.exports.is_empty());
    assert_eq!(season.arrivals.len(),2);
    assert_eq!(season.after_logistics.tanks[&tank(3)].mass_fg(),514*FG_PER_GRAM);
    assert!(matches!(&season.next,NextInterval::Refused(SettlementError::Tank {
        source:TankError::MaximumMassExceeded {actual_fg,maximum_fg,..},..
    }) if *actual_fg==1028*FG_PER_GRAM && *maximum_fg==PRODUCT_CAPACITY_FG));
    assert_eq!(season.closing,season.after_logistics);
    assert_eq!(season.closing.process.end(),SimTimeNs(HOUR_NS));
    assert_eq!(season.closing.process.steps(),1);
}

#[test]
fn complete_season_closes_atoms_traces_ash_and_actual_mass_for_accepted_or_refused_next_step() {
    for settings in [Settings::default(),
        Settings {lift_intermediates:false,..Settings::default()},
        Settings {arriving_oil_umol:0,..Settings::default()}]
    {
        let season=run_case(settings).unwrap();
        let (inflows,outflows)=whole_boundary(&season);
        assert_eq!(atoms(&inflows),atoms(&outflows));
        assert_eq!(mass_fg(&inflows),mass_fg(&outflows));
        // Only material in the explicit physical boundary counts. Rundown
        // streams already stored in tanks are not counted again as exports.
        assert_eq!(mass_fg(&season.opening.inventories()),2_764_390_002_437_000_000);
        if settings.arriving_oil_umol==2_000_000 {
            assert_eq!(mass_fg(&inflows),3_455_780_004_874_000_000);
            let (_,ash)=atoms(&inflows); assert_eq!(ash,58);
        }
    }
    let season=run_case(Settings::default()).unwrap();
    assert_eq!(mass_fg(&season.closing.inventories()),2_933_710_001_392_000_000);
    // First interval stores its actual off-gas; the second exports that old
    // holdup and retains its newly generated gas. Both generations are counted.
    assert_eq!(mass_fg(&accepted(&season).exports.values().map(|s|&s.inventory).collect::<Vec<_>>()),
        8_070_003_482_000_000);
}

#[test]
fn replenished_internal_feed_does_not_mint_coverage_or_certify_intermediate_lifts() {
    let season=run_case(Settings::default()).unwrap();
    let feed=&season.after_logistics.tanks[&tank(1)];
    assert_eq!(feed.spec().service,TankService::Intermediate);
    assert_eq!(feed.generation(),1);
    assert_eq!(feed.coverage().unwrap().generation(),0);
    assert_eq!(season.after_logistics.tanks[&tank(3)].spec().service,TankService::Intermediate);
    assert!(season.after_logistics.tanks[&tank(3)].coverage().is_none());
    assert!(season.closing.tanks[&tank(3)].coverage().is_none());
    assert_eq!(season.logistics.draws.len(),1);
    assert_eq!(season.logistics.draws[0].source,tank(3));
}

#[test]
fn explicit_interval_amounts_do_not_scale_with_duration_or_invent_missing_cargo() {
    let season=run_case(Settings::default()).unwrap();
    let next=accepted(&season);
    assert_eq!(next.receipt.end().0-next.receipt.start().0,2*HOUR_NS);
    assert_eq!(season.closing.process.totals().material.inflows.atoms_nmol[6],96_000_000_000);
    assert_eq!(season.closing.process.totals().energy.residual_j,0);
    assert_eq!(season.closing.process.totals().energy.cumulative_abs_residual_j,0);
    let less_oil=run_case(Settings {arriving_oil_umol:0,..Settings::default()}).unwrap();
    let next=accepted(&less_oil);
    assert_eq!(next.flowsheet.units[&id("HCU")].reaction_extents[0].1.0,750_000);
    assert_eq!(next.flowsheet.units[&id("HCU")].reaction_extents[1].1.0,375_000);
    assert_eq!(less_oil.closing.tanks[&tank(3)].mass_fg(),771*FG_PER_GRAM/2);
    assert_eq!(less_oil.arrivals.len(),1);
    assert_ne!(less_oil.digest,season.digest);
}

#[test]
fn season_receipts_repeat_and_invalid_cargo_amounts_refuse() {
    let a=run_case(Settings::default()).unwrap();
    let b=run_case(Settings::default()).unwrap();
    assert_eq!(a.digest,b.digest);
    assert_eq!(a.closing,b.closing);
    assert_eq!(a.logistics.receipt,b.logistics.receipt);
    for settings in [
        Settings {arriving_oil_umol:-1,..Settings::default()},
        Settings {arriving_oil_umol:2_000_001,..Settings::default()},
        Settings {arriving_hydrogen_umol:-1,..Settings::default()},
        Settings {arriving_hydrogen_umol:10_000_001,..Settings::default()},
        Settings {lift_intermediates:false,arriving_oil_umol:0,arriving_hydrogen_umol:0},
    ] {assert!(run_case(settings).is_err());}
}
