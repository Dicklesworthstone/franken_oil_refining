//! The movement ledger (BD-123.2; plan section 20.5): every physical move of oil once, and for each exactly one event for the accounts.
//!
//! A [`MovementLedger`] moves the oil itself, by the operations of [`TankFarm`]. So the amount that it writes down is the one that left and arrived, and not the
//! one that somebody asked for. If anything is refused, neither the farm nor the ledger has changed.
//!
//! Oil that crosses the border of the site, over a line, a berth or a rack, is a [`CustodyMovementEvent`]: it has a ticket, a measurement, two parties and the
//! act of the person who approved the ticket. Oil that stays inside is an [`InternalMovementEvent`], which has room for none of these, so nobody's title changes.
//!
//! Accounting is another crate's work. It reads the events, and [`matched`] tells it whether it got one for each movement.

use crate::{
    BlendDraw, BlendError, BlendOutcome, CustodyMeasurement, DrawFraction, ElementQualitySpec,
    ExactApportioner, MovementError, ReceiptInput, ReferenceKind, SegClassId, SimTimeNs,
    TankContents, TankError, TankFarm, TankId, TankService, UnitId, Withdrawal,
};
use forl_qty::{CustodyStatus, NonCustodyReason, TableScope};
use forl_types::{
    CertificateId, Digest32, DigestEncoder, Encoder, HumanActId, LineupId, MovementId, PartyId,
    QuadTemporalStamp, TicketId, TitlePointId, ValuationPolicyRef,
};
use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;

/// The one act by which a person approves a custody ticket (plan section 44.7). Whom a site lets do it, its own policy says.
pub const CUSTODY_ACT: &str = "HA-CUSTODY-TICKET";

const CHAIN: &str = "forl.tankage.movement-ledger.provisional.v1";

/// Where a move starts or ends.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeRef {
    Tank(TankId),
    /// An inlet or an outlet of a unit, by its number.
    UnitPort {
        unit: UnitId,
        port: u16,
    },
    Line(ReferenceKind),
    Berth(ReferenceKind),
    Rack(ReferenceKind),
}

impl NodeRef {
    /// Lines, berths and racks are where oil comes to the site and leaves it.
    pub fn is_border(&self) -> bool {
        matches!(self, Self::Line(_) | Self::Berth(_) | Self::Rack(_))
    }

    fn encode(&self, bytes: &mut Encoder) {
        let (tag, name) = match self {
            Self::Tank(tank) => (0, tank.as_str()),
            Self::UnitPort { unit, .. } => (1, unit.as_str()),
            Self::Line(name) => (2, name.as_str()),
            Self::Berth(name) => (3, name.as_str()),
            Self::Rack(name) => (4, name.as_str()),
        };
        bytes.field(&[tag]);
        bytes.field(name.as_bytes());
        if let Self::UnitPort { port, .. } = self {
            bytes.field(&port.to_le_bytes());
        }
    }
}

/// A way through the valves: from where, to where, and what class of oil its pipe is kept for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lineup {
    pub from: NodeRef,
    pub to: NodeRef,
    pub class: SegClassId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Executor {
    /// A standing order of the schedule.
    Schedule,
    FieldCrew,
    /// The simulated staff of a world without an agent.
    ReferenceCast,
}

/// A move that is asked for. `stamp` holds valid from its first drop to its last one, and the farm takes it as done at its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: MovementId,
    pub lineup: LineupId,
    pub executed_by: Executor,
    pub stamp: QuadTemporalStamp<SimTimeNs>,
}

/// Who divides the stock of a tank, and how its receipts are bound.
pub struct Divider<'a, A: ExactApportioner> {
    pub allocator: &'a A,
    /// One digest for a list of receipts, such as `forl_balance::ApportionmentReceipt::digest_all`.
    pub digest: fn(&[A::Receipt]) -> Digest32,
}

/// How much to draw from a tank.
pub struct Draw<'a, A: ExactApportioner> {
    pub fraction: DrawFraction,
    pub by: Divider<'a, A>,
    /// The specification for which the tank's stock was released, if the release has to cover this draw.
    pub released: Option<Digest32>,
}

/// What moved. The amount is exact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movement {
    pub id: MovementId,
    pub at: SimTimeNs,
    pub from: NodeRef,
    pub to: NodeRef,
    pub amount: TankContents,
    pub mass_fg: u128,
    pub lineup: LineupId,
    pub executed_by: Executor,
    pub stamp: QuadTemporalStamp<SimTimeNs>,
    /// The receipts by which a tank's stock was divided, its material and its origins. None for oil that came whole.
    pub allocation: Option<[Digest32; 2]>,
}

/// An act of a person that somebody else keeps the record of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HumanActRef {
    pub act: HumanActId,
    pub record: Digest32,
}

/// The papers of a custody transfer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Custody {
    pub ticket: TicketId,
    pub measured: CustodyMeasurement,
    pub title_from: PartyId,
    pub title_to: PartyId,
    pub title_point: TitlePointId,
    /// A product leaves only with a certificate of analysis.
    pub coa: Option<CertificateId>,
    pub approval: HumanActRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustodyMovementEvent {
    pub movement: MovementId,
    pub custody: Custody,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InternalMoveKind {
    UnitCharge,
    UnitRundown,
    TankToTank,
    BlendDraw,
}

/// Oil that moved inside the site. There is no place for a ticket, an act or a new owner:
///
/// ```compile_fail,E0609
/// fn ticket(event: &forl_tankage::InternalMovementEvent) {
///     let _ = &event.ticket;
/// }
/// ```
/// ```
/// fn ticket(event: &forl_tankage::CustodyMovementEvent) {
///     let _ = &event.custody.ticket;
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InternalMovementEvent {
    pub movement: MovementId,
    pub kind: InternalMoveKind,
    pub from: NodeRef,
    pub to: NodeRef,
    pub amount: TankContents,
    /// The basis on which it is booked: exact mass.
    pub mass_fg: u128,
    /// By which standard cost or transfer price.
    pub valuation: ValuationPolicyRef,
}

/// What the accounts learn of a movement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerMovementEvent {
    Custody(Box<CustodyMovementEvent>),
    Internal(Box<InternalMovementEvent>),
}

impl LedgerMovementEvent {
    pub fn movement(&self) -> &MovementId {
        match self {
            Self::Custody(event) => &event.movement,
            Self::Internal(event) => &event.movement,
        }
    }
}

/// How a move that is asked for goes to the accounts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Account {
    Custody(Box<Custody>),
    Internal(ValuationPolicyRef),
}

/// A movement with its event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    movement: Movement,
    event: LedgerMovementEvent,
}

/// Why movements and events do not go together, or not into this ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerRefusal {
    /// A movement under this number stands in the ledger, or twice in the batch.
    MovedTwice(MovementId),
    WithoutEvent(MovementId),
    TwoEvents(MovementId),
    EventWithoutMovement(MovementId),
    /// Oil crossed the border without papers, or it stayed inside and has some, or the event tells of another kind of move.
    OtherArm(MovementId),
    /// The event tells of other places or another amount than the movement.
    OtherValues(MovementId),
    UnknownLineup(LineupId),
    /// The lineup leads from somewhere else or to somewhere else.
    OtherLineup(MovementId),
    /// A custody ticket is approved by one act only.
    OtherAct(HumanActId),
    NoCertificate(TankId),
}

impl LedgerRefusal {
    /// 902 for papers that do not fit together. Certificates (403) and acts of persons are `forl-warrant`'s to refuse, so here they get no code.
    pub fn refusal_code(&self) -> Option<u16> {
        match self {
            Self::OtherAct(_) | Self::NoCertificate(_) => None,
            Self::MovedTwice(_)
            | Self::WithoutEvent(_)
            | Self::TwoEvents(_)
            | Self::EventWithoutMovement(_)
            | Self::OtherArm(_)
            | Self::OtherValues(_)
            | Self::UnknownLineup(_)
            | Self::OtherLineup(_) => Some(902),
        }
    }
}

impl std::fmt::Display for LedgerRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MovedTwice(id) => write!(f, "movement {} came twice", id.as_str()),
            Self::WithoutEvent(id) => write!(f, "movement {} has no event", id.as_str()),
            Self::TwoEvents(id) => write!(f, "movement {} has two events", id.as_str()),
            Self::EventWithoutMovement(id) => {
                write!(
                    f,
                    "an event tells of movement {}, which did not come",
                    id.as_str()
                )
            }
            Self::OtherArm(id) => {
                write!(
                    f,
                    "the event of movement {} is of another kind",
                    id.as_str()
                )
            }
            Self::OtherValues(id) => {
                write!(
                    f,
                    "the event of movement {} tells of other oil",
                    id.as_str()
                )
            }
            Self::UnknownLineup(id) => write!(f, "nobody knows lineup {}", id.as_str()),
            Self::OtherLineup(id) => {
                write!(f, "the lineup of movement {} leads elsewhere", id.as_str())
            }
            Self::OtherAct(act) => {
                write!(
                    f,
                    "{} approves no custody ticket, {CUSTODY_ACT} does",
                    act.as_str()
                )
            }
            Self::NoCertificate(tank) => {
                write!(
                    f,
                    "a product leaves {} without a certificate",
                    tank.as_str()
                )
            }
        }
    }
}

impl std::error::Error for LedgerRefusal {}

/// A refused move. What the farm or its allocator refused comes unchanged.
#[derive(Debug, PartialEq, Eq)]
pub enum LedgerError<E = Infallible> {
    Farm(MovementError<E>),
    Blend(BlendError<E>),
    Ledger(LedgerRefusal),
}

impl<E> From<TankError> for LedgerError<E> {
    fn from(error: TankError) -> Self {
        Self::Farm(MovementError::Tank(error))
    }
}

impl<E> From<MovementError<E>> for LedgerError<E> {
    fn from(error: MovementError<E>) -> Self {
        Self::Farm(error)
    }
}

impl<E> From<LedgerRefusal> for LedgerError<E> {
    fn from(refusal: LedgerRefusal) -> Self {
        Self::Ledger(refusal)
    }
}

impl<E: std::fmt::Debug> std::fmt::Display for LedgerError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Farm(error) => error.fmt(f),
            Self::Blend(error) => error.fmt(f),
            Self::Ledger(refusal) => refusal.fmt(f),
        }
    }
}

impl<E: std::fmt::Debug> std::error::Error for LedgerError<E> {}

impl InternalMoveKind {
    /// Between two tanks it can be either of two, and the caller says which. Over the border it is none.
    fn between(from: &NodeRef, to: &NodeRef) -> Option<Self> {
        match (from, to) {
            (NodeRef::Tank(_), NodeRef::UnitPort { .. }) => Some(Self::UnitCharge),
            (NodeRef::UnitPort { .. }, NodeRef::Tank(_)) => Some(Self::UnitRundown),
            (NodeRef::Tank(_), NodeRef::Tank(_)) => Some(Self::TankToTank),
            _ => None,
        }
    }
}

impl Entry {
    /// Refuses an event that does not tell of this very movement.
    fn new(movement: Movement, event: LedgerMovementEvent) -> Result<Self, LedgerRefusal> {
        let Movement { id, from, to, .. } = &movement;
        match &event {
            LedgerMovementEvent::Custody(event) => {
                if !(from.is_border() || to.is_border()) {
                    return Err(LedgerRefusal::OtherArm(id.clone()));
                }
                let act = &event.custody.approval.act;
                if act.as_str() != CUSTODY_ACT {
                    return Err(LedgerRefusal::OtherAct(act.clone()));
                }
            }
            LedgerMovementEvent::Internal(event) => {
                let kind = InternalMoveKind::between(from, to);
                let blended = event.kind == InternalMoveKind::BlendDraw
                    && kind == Some(InternalMoveKind::TankToTank);
                if !blended && kind != Some(event.kind) {
                    return Err(LedgerRefusal::OtherArm(id.clone()));
                }
                let same = (&event.from, &event.to, &event.amount, event.mass_fg)
                    == (from, to, &movement.amount, movement.mass_fg);
                if !same {
                    return Err(LedgerRefusal::OtherValues(id.clone()));
                }
            }
        }
        Ok(Self { movement, event })
    }

    pub fn movement(&self) -> &Movement {
        &self.movement
    }

    pub fn event(&self) -> &LedgerMovementEvent {
        &self.event
    }

    /// Everything that the ledger's chain binds of this entry. A claim and a stock stand by their digests.
    pub fn record(&self) -> Vec<u8> {
        let Movement {
            id,
            at,
            from,
            to,
            amount,
            mass_fg,
            lineup,
            executed_by,
            stamp,
            allocation,
        } = &self.movement;
        let mut bytes = Encoder::new();
        bytes.field(id.as_str().as_bytes());
        bytes.field(&at.0.to_le_bytes());
        from.encode(&mut bytes);
        to.encode(&mut bytes);
        bytes.field(amount.digest().as_bytes());
        bytes.field(&mass_fg.to_le_bytes());
        bytes.field(lineup.as_str().as_bytes());
        bytes.field(&[*executed_by as u8]);
        bytes.field(&stamp.encode());
        bytes.field(&[u8::from(allocation.is_some())]);
        for digest in allocation.iter().flatten() {
            bytes.field(digest.as_bytes());
        }
        match &self.event {
            LedgerMovementEvent::Custody(event) => {
                bytes.field(&[0]);
                event.custody.encode(&mut bytes);
            }
            // Its places and its amount are the movement's.
            LedgerMovementEvent::Internal(event) => {
                bytes.field(&[1, event.kind as u8]);
                bytes.field(event.valuation.as_str().as_bytes());
            }
        }
        bytes.into_bytes()
    }
}

impl Custody {
    fn encode(&self, bytes: &mut Encoder) {
        let Self {
            ticket,
            measured,
            title_from,
            title_to,
            title_point,
            coa,
            approval: HumanActRef { act, record },
        } = self;
        let coa = coa.as_ref().map_or("", CertificateId::as_str);
        for text in [
            ticket.as_str(),
            title_from.as_str(),
            title_to.as_str(),
            title_point.as_str(),
            coa,
            act.as_str(),
        ] {
            bytes.field(text.as_bytes());
        }
        bytes.field(record.as_bytes());
        for claim in measured.ids() {
            bytes.field(claim.as_bytes());
        }
        match measured.grade() {
            CustodyStatus::CustodyGrade { hook, table, scope } => {
                let real = *scope == TableScope::Production;
                bytes.field(&[u8::from(real)]);
                bytes.field(hook.as_str().as_bytes());
                bytes.field(table.as_bytes());
            }
            CustodyStatus::NonCustody { reason } => {
                let reason: NonCustodyReason = *reason;
                bytes.field(&[2, reason as u8]);
            }
        }
    }
}

/// Pairs movements with their events by their numbers, in the order of the movements. Refuses the whole batch unless every movement has exactly one event that
/// tells of it. As many events as movements are not enough: one number twice and another one missing have the right count too.
pub fn matched(
    movements: Vec<Movement>,
    events: Vec<LedgerMovementEvent>,
) -> Result<Vec<Entry>, LedgerRefusal> {
    let mut seen = BTreeSet::new();
    if let Some(twice) = movements.iter().find(|one| !seen.insert(&one.id)) {
        return Err(LedgerRefusal::MovedTwice(twice.id.clone()));
    }
    let mut told = BTreeMap::new();
    for event in events {
        let id = event.movement().clone();
        if !seen.contains(&id) {
            return Err(LedgerRefusal::EventWithoutMovement(id));
        }
        if told.insert(id.clone(), event).is_some() {
            return Err(LedgerRefusal::TwoEvents(id));
        }
    }
    let pairs = movements.into_iter().map(|movement| {
        let event = told.remove(&movement.id);
        let event = event.ok_or_else(|| LedgerRefusal::WithoutEvent(movement.id.clone()))?;
        Entry::new(movement, event)
    });
    pairs.collect()
}

/// The head of a ledger with these records, in this order. Whoever keeps the records and the head somewhere can see by this whether a byte has changed.
pub fn chain<'r>(records: impl IntoIterator<Item = &'r [u8]>) -> Digest32 {
    let start = Digest32::of(CHAIN, &[]);
    records.into_iter().fold(start, linked)
}

fn linked(head: Digest32, record: &[u8]) -> Digest32 {
    let mut next = DigestEncoder::new(CHAIN);
    next.field(head.as_bytes());
    next.field(record);
    next.digest()
}

/// Entries only come and never go, and each is chained to all before it. It is a model in memory: no format of it may freeze before the owner has ruled
/// (ADR-017).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovementLedger {
    lineups: BTreeMap<LineupId, Lineup>,
    entries: Vec<Entry>,
    places: BTreeMap<MovementId, usize>,
    head: Digest32,
}

impl MovementLedger {
    pub fn new(lineups: BTreeMap<LineupId, Lineup>) -> Self {
        Self {
            lineups,
            entries: Vec::new(),
            places: BTreeMap::new(),
            head: chain([]),
        }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, id: &MovementId) -> Option<&Entry> {
        self.places.get(id).map(|place| &self.entries[*place])
    }

    pub fn head(&self) -> Digest32 {
        self.head
    }

    /// Writes down what has moved already, all of the batch or nothing. It does not see what the tanks hold, so only [`Self::draw`] asks a product for
    /// its certificate.
    pub fn append(
        &mut self,
        movements: Vec<Movement>,
        events: Vec<LedgerMovementEvent>,
    ) -> Result<(), LedgerRefusal> {
        let entries = matched(movements, events)?;
        for Entry { movement, .. } in &entries {
            if self.places.contains_key(&movement.id) {
                return Err(LedgerRefusal::MovedTwice(movement.id.clone()));
            }
            let lineup = self.lineup(&movement.lineup)?;
            if (&lineup.from, &lineup.to) != (&movement.from, &movement.to) {
                return Err(LedgerRefusal::OtherLineup(movement.id.clone()));
            }
        }
        for entry in entries {
            self.head = linked(self.head, &entry.record());
            let id = entry.movement.id.clone();
            self.places.insert(id, self.entries.len());
            self.entries.push(entry);
        }
        Ok(())
    }

    fn lineup(&self, id: &LineupId) -> Result<&Lineup, LedgerRefusal> {
        let lineup = self.lineups.get(id);
        lineup.ok_or_else(|| LedgerRefusal::UnknownLineup(id.clone()))
    }

    /// May oil of this class go through the lineup's pipe, and from there into the tank? 116 if not. The farm checks the two ends against each other itself.
    fn admits<E>(
        &self,
        farm: &TankFarm<'_>,
        lineup: &LineupId,
        oil: &SegClassId,
        tank: Option<&TankId>,
    ) -> Result<(), LedgerError<E>> {
        let pipe = &self.lineup(lineup)?.class;
        farm.segregation().check(oil, pipe)?;
        if let Some(tank) = tank {
            farm.segregation().check(pipe, class_of(farm, tank)?)?;
        }
        Ok(())
    }

    fn book<E>(
        &mut self,
        movement: Movement,
        account: Account,
        blended: bool,
    ) -> Result<(), LedgerError<E>> {
        let event = told(&movement, account, blended)?;
        Ok(self.append(vec![movement], vec![event])?)
    }

    /// Oil comes into a tank, over the border or from a unit.
    pub fn fill(
        &mut self,
        farm: &mut TankFarm<'_>,
        order: Order,
        from: NodeRef,
        tank: &TankId,
        input: ReceiptInput,
        account: Account,
    ) -> Result<(), LedgerError> {
        self.admits(farm, &order.lineup, &input.segregation, Some(tank))?;
        let amount = input.contents.clone();
        let mut filled = farm.clone();
        let receipt = filled.receive(tank, order.stamp.valid().1, vec![input])?;
        let to = NodeRef::Tank(tank.clone());
        let movement = order.done(from, to, amount, receipt.moved_mass_fg(), None);
        self.book(movement, account, false)?;
        *farm = filled;
        Ok(())
    }

    /// Oil goes out of a tank, over the border or to a unit. It comes back with the allocator's receipts.
    pub fn draw<A: ExactApportioner>(
        &mut self,
        farm: &mut TankFarm<'_>,
        order: Order,
        tank: &TankId,
        to: NodeRef,
        draw: &Draw<'_, A>,
        account: Account,
    ) -> Result<Withdrawal<A::Receipt>, LedgerError<A::Error>> {
        self.admits(farm, &order.lineup, class_of(farm, tank)?, None)?;
        let service = farm.tank(tank).map(|tank| tank.spec().service);
        let product = matches!(service, Some(TankService::Product | TankService::Blend));
        if let Account::Custody(papers) = &account
            && product
            && papers.coa.is_none()
        {
            return Err(LedgerRefusal::NoCertificate(tank.clone()).into());
        }
        let at = order.stamp.valid().1;
        let mut drawn = farm.clone();
        let withdrawal = match draw.released {
            Some(spec) => drawn.withdraw_covered(tank, at, draw.fraction, spec, draw.by.allocator),
            None => drawn.withdraw(tank, at, draw.fraction, draw.by.allocator),
        }?;
        let from = NodeRef::Tank(tank.clone());
        let movement = order.drawn(from, to, &withdrawal, draw.by.digest);
        self.book(movement, account, false)?;
        *farm = drawn;
        Ok(withdrawal)
    }

    /// Oil goes from one tank to another.
    pub fn transfer<A: ExactApportioner>(
        &mut self,
        farm: &mut TankFarm<'_>,
        order: Order,
        [from, to]: [&TankId; 2],
        fraction: DrawFraction,
        by: &Divider<'_, A>,
        valuation: ValuationPolicyRef,
    ) -> Result<Withdrawal<A::Receipt>, LedgerError<A::Error>> {
        self.admits(farm, &order.lineup, class_of(farm, from)?, Some(to))?;
        let at = order.stamp.valid().1;
        let mut moved = farm.clone();
        let withdrawal = moved.transfer(from, to, at, fraction, by.allocator)?;
        let ends = [from, to].map(|tank| NodeRef::Tank(tank.clone()));
        let [from, to] = ends;
        let movement = order.drawn(from, to, &withdrawal, by.digest);
        self.book(movement, Account::Internal(valuation), false)?;
        *farm = moved;
        Ok(withdrawal)
    }

    /// Oil from several tanks goes into one at the same time, and what is in it then has to meet the specification. Each draw is a movement of its own.
    pub fn blend<A: ExactApportioner>(
        &mut self,
        farm: &mut TankFarm<'_>,
        draws: Vec<(Order, BlendDraw)>,
        to: &TankId,
        specification: &ElementQualitySpec,
        by: &Divider<'_, A>,
        valuation: &ValuationPolicyRef,
    ) -> Result<BlendOutcome<A::Receipt>, LedgerError<A::Error>> {
        let mut at = None;
        for (order, draw) in &draws {
            let class = class_of(farm, &draw.source)?;
            self.admits(farm, &order.lineup, class, Some(to))?;
            // All come in together, when the last of them has come.
            at = at.max(Some(order.stamp.valid().1));
        }
        let at = at.ok_or(LedgerError::Blend(BlendError::EmptyRecipe))?;
        let mut blended = farm.clone();
        let recipe = draws.iter().map(|(_, draw)| draw.clone()).collect();
        let outcome = blended.blend(to, at, recipe, specification, by.allocator);
        let outcome = outcome.map_err(LedgerError::Blend)?;
        let (mut movements, mut events) = (Vec::new(), Vec::new());
        for (order, draw) in draws {
            let source = Some(&draw.source);
            let withdrawal = outcome.withdrawals.iter();
            let withdrawal = withdrawal
                .clone()
                .find(|one| one.receipt.source() == source);
            let withdrawal =
                withdrawal.ok_or_else(|| TankError::UnknownTank(draw.source.clone()))?;
            let [from, to] = [&draw.source, to].map(|tank| NodeRef::Tank(tank.clone()));
            let movement = order.drawn(from, to, withdrawal, by.digest);
            events.push(told(&movement, Account::Internal(valuation.clone()), true)?);
            movements.push(movement);
        }
        self.append(movements, events)?;
        *farm = blended;
        Ok(outcome)
    }
}

fn class_of<'f>(farm: &'f TankFarm<'_>, tank: &TankId) -> Result<&'f SegClassId, TankError> {
    let found = farm.tank(tank).map(|tank| &tank.spec().segregation);
    found.ok_or_else(|| TankError::UnknownTank(tank.clone()))
}

/// The event of a movement that is booked this way.
fn told(
    movement: &Movement,
    account: Account,
    blended: bool,
) -> Result<LedgerMovementEvent, LedgerRefusal> {
    let Movement { id, from, to, .. } = movement;
    Ok(match account {
        Account::Custody(custody) => LedgerMovementEvent::Custody(Box::new(CustodyMovementEvent {
            movement: id.clone(),
            custody: *custody,
        })),
        Account::Internal(valuation) => {
            let kind = InternalMoveKind::between(from, to);
            let kind = kind.ok_or_else(|| LedgerRefusal::OtherArm(id.clone()))?;
            LedgerMovementEvent::Internal(Box::new(InternalMovementEvent {
                movement: id.clone(),
                kind: if blended {
                    InternalMoveKind::BlendDraw
                } else {
                    kind
                },
                from: from.clone(),
                to: to.clone(),
                amount: movement.amount.clone(),
                mass_fg: movement.mass_fg,
                valuation,
            }))
        }
    })
}

impl Order {
    fn done(
        self,
        from: NodeRef,
        to: NodeRef,
        amount: TankContents,
        mass_fg: u128,
        allocation: Option<[Digest32; 2]>,
    ) -> Movement {
        let Self {
            id,
            lineup,
            executed_by,
            stamp,
        } = self;
        Movement {
            id,
            at: stamp.valid().1,
            from,
            to,
            amount,
            mass_fg,
            lineup,
            executed_by,
            stamp,
            allocation,
        }
    }

    fn drawn<R>(
        self,
        from: NodeRef,
        to: NodeRef,
        moved: &Withdrawal<R>,
        digest: fn(&[R]) -> Digest32,
    ) -> Movement {
        let receipts = [&moved.material_receipts, &moved.origin_receipts];
        let allocation = Some(receipts.map(|receipts| digest(receipts)));
        let mass_fg = moved.receipt.moved_mass_fg();
        self.done(from, to, moved.contents.clone(), mass_fg, allocation)
    }
}
