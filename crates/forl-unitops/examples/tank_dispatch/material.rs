//! Supplied synthetic cargo compositions and atmospheric-cut recoveries.

use forl_stream::origin::OriginId;
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SpeciesToken};
use forl_unitops::cdu::{CutCard, Draw, FeedAccount, Recoveries};

pub const WATER: ComponentIx = ComponentIx(0);
pub const LIGHT: ComponentIx = ComponentIx(1);
pub const HEAVY: ComponentIx = ComponentIx(2);
pub const BENZENE: ComponentIx = ComponentIx(3);

pub fn context() -> (ComponentLayout, AtomicWeights) {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-tank-dispatch").unwrap(),
        digest: Digest32::of("tank-dispatch", b"material-v1"),
    };
    let species = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    let pseudo = |name: &str| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: revision.clone(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (LIGHT, pseudo("light-oil")),
            (HEAVY, pseudo("heavy-oil")),
            (BENZENE, species("C6H6", vec![(1, 6), (6, 6)])),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        Digest32::of("tank-dispatch", b"synthetic-integer-weights"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
            (23, 51_000_000),
            (28, 59_000_000),
            (80, 200_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

pub fn origin_ids() -> [OriginId; 2] {
    [b"cargo-a".as_slice(), b"cargo-b".as_slice()].map(|tag| OriginId {
        source: Digest32::of("tank-dispatch.source", tag),
        card: Digest32::of("tank-dispatch.synthetic-grade-card", tag),
    })
}

/// Both carriers include sulfur, nitrogen, metals and ash. Species have signed
/// sub-micromole carries; bound organic chlorine and free salts must all survive.
pub fn cargos(layout: &ComponentLayout) -> [StreamInventory; 2] {
    let attributed = |bulk_umol, ash_ug| MaterialAmount::Attributed { bulk_umol, ash_ug };
    let species = |umol, carry_nmol| MaterialAmount::Species { umol, carry_nmol };
    [
        StreamInventory::new(
            layout,
            [
                (WATER, species(120_001, -160)),
                (
                    LIGHT,
                    attributed([800_000, 1_600_000, 16_000, 8_000, 0, 8, 16], 80),
                ),
                (
                    HEAVY,
                    attributed([200_000, 300_000, 16_000, 8_000, 8_000, 16, 24], 160),
                ),
                (BENZENE, species(100_000, 160)),
            ],
            [
                (TraceAccount::OrganicChlorine(LIGHT), 160),
                (TraceAccount::OrganicChlorine(HEAVY), 80),
                (TraceAccount::SodiumChloride, 800),
                (TraceAccount::Mercury, 80),
            ],
        )
        .unwrap(),
        StreamInventory::new(
            layout,
            [
                (WATER, species(79_999, 320)),
                (
                    LIGHT,
                    attributed([200_000, 400_000, 8_000, 4_000, 0, 8, 8], 40),
                ),
                (
                    HEAVY,
                    attributed([800_000, 1_200_000, 64_000, 32_000, 16_000, 32, 56], 200),
                ),
                (BENZENE, species(60_000, -80)),
            ],
            [
                (TraceAccount::OrganicChlorine(LIGHT), 80),
                (TraceAccount::OrganicChlorine(HEAVY), 240),
                (TraceAccount::SodiumChloride, 1600),
                (TraceAccount::Mercury, 160),
            ],
        )
        .unwrap(),
    ]
}

/// These recoveries are supplied development characterization, not a column
/// solve. There is no default recovery for an uncharacterized incoming account.
pub fn cut_card(layout: &ComponentLayout) -> (CutCard, Digest32) {
    let rows: [(FeedAccount, Recoveries); 6] = [
        (FeedAccount::Component(WATER), Draw::SourWater.exclusive()),
        (FeedAccount::Component(LIGHT), [0, 3, 0, 1, 0, 0, 0]),
        (FeedAccount::Component(HEAVY), [0, 0, 0, 1, 0, 3, 0]),
        (FeedAccount::Component(BENZENE), Draw::Naphtha.exclusive()),
        (
            FeedAccount::FreeTrace(TraceAccount::SodiumChloride),
            Draw::SourWater.exclusive(),
        ),
        (
            FeedAccount::FreeTrace(TraceAccount::Mercury),
            Draw::AtmosphericResidue.exclusive(),
        ),
    ];
    let mut bytes = Encoder::new();
    bytes.field(layout.digest().as_bytes());
    bytes
        .field(b"water;light;heavy;benzene;sodium-chloride;mercury;bound-chlorine-follows-carrier");
    for (_, recovery) in rows {
        for weight in recovery {
            bytes.field(&weight.to_le_bytes());
        }
    }
    let digest = Digest32::of(
        "forl.tank-dispatch.cut-characterization.v1",
        &bytes.into_bytes(),
    );
    (CutCard::new(layout, rows).unwrap(), digest)
}
