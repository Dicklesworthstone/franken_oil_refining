//! FORL-qualified non-formula IDs for C4+ isomers and byte-equality collision guard
//! (plan §53.2, §54.1–§54.2, FE-07; BD-053).
//!
//! Pure K0 C0 module: no IO, no clock, no RNG, no `unsafe`. Every token passes the R-ST-1
//! grammar (`[A-Za-z0-9][A-Za-z0-9._-]{0,127}`) through `forl_types::SpeciesToken::parse`,
//! relaying `511 strict_string_parse` with `raised_by = "forl-types"`. Collision (`911`) and
//! unratified/banned prefix (`914`) refusals are raised by `forl-basis` per P1 ruling S2 G03-Q5.

use crate::{TbpLump, TbpSpecies};
use forl_types::{
    Digest32, Encoder, IdError, ReferenceKind, Refusal, RefusalAdapterError, SpeciesToken,
};
use std::collections::BTreeMap;
use std::fmt;

/// Pinned FrankenSim commit from plan §53.2 / §54.2.
pub const FS_REV_PINNED: &str = "819d36bd96";

/// The 12 FrankenSim species IDs at `819d36bd96` (10 `seed-v1` + 2 `kitchen-v1`, §53.2).
/// `C4H10` is `lpg-n-butane` (n-butane), never isobutane.
pub const FS_CORPUS_SPECIES_IDS: [&str; 12] = [
    "Ar", "CO2", "CO", "He", "CH4", "Ne", "N2", "O2", "SF6", "H2O", "C3H8", "C4H10",
];

/// R-ST-3: the only five formulas with a single isomer in scope that FORL may mint as
/// bare formula tokens (after `OPEN-OWN-02` or inside an isolated fixture store).
pub const UNIQUE_FORMULA_TOKENS: [&str; 5] = ["H2", "H2S", "NH3", "C2H6", "C2H4"];

/// §54.1 banned prefixes / legacy names: always refuse `914 pack_prefix_unratified`.
pub const BANNED_PREFIX_STEMS: [&str; 5] =
    ["fchem", "foil", "Assayer", "ProcessRoute", "MoleculeId"];

/// §54.2 `FsSpeciesIdText`: a FrankenSim species ID read as a strict string (R-ST-1; INV-OWN-08).
/// Byte-compared, never case-folded.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct FsSpeciesIdText(SpeciesToken);

impl FsSpeciesIdText {
    /// Parse via `forl_types::SpeciesToken::parse`, relaying 511 `strict_string_parse` (`forl-types`).
    pub fn parse(raw: &str) -> Result<Self, IdError> {
        SpeciesToken::parse(raw).map(Self)
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn as_token(&self) -> &SpeciesToken {
        &self.0
    }

    pub fn into_token(self) -> SpeciesToken {
        self.0
    }
}

impl fmt::Display for FsSpeciesIdText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Reference to a ratified owner ruling (required for shared-store mints: `OPEN-OWN-02`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnerRulingRef {
    pub ruling_id: String,
    pub prefix: String,
    pub adr_digest: Digest32,
}

/// Identifier of an isolated fixture store (FE-07: permitted at M0 without `OPEN-OWN-02`,
/// never emitted into a shared store).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct FixtureStoreId(String);

impl FixtureStoreId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Target store and prefix scope for qualifying or minting a species token.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PrefixScope {
    /// Attempt to mint into a shared store without an `OPEN-OWN-02` ruling (always refuses 914).
    UnratifiedShared { prefix: String, store: String },
    /// Shared-store mint backed by an explicit `OPEN-OWN-02` owner ruling reference.
    Ratified(OwnerRulingRef),
    /// Isolated fixture store mint (FE-07: allowed at M0, tagged fixture-only).
    IsolatedFixture {
        store: FixtureStoreId,
        prefix: String,
    },
}

/// Provenance of a species token (§54.2 `SpeciesOrigin`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpeciesOrigin {
    /// Read from an upstream FrankenSim species pack (no prefix ruling required, R-ST-2).
    FsRead {
        id: FsSpeciesIdText,
        fs_rev: String,
        pack: String,
    },
    /// Minted by FORL for a shared store under an `OPEN-OWN-02` ruling.
    ForlMinted { ruling: OwnerRulingRef },
    /// Minted by FORL inside an isolated fixture store only (never shared, FE-07).
    FixtureOnly {
        store: FixtureStoreId,
        prefix: String,
    },
    /// Unratified shared-store candidate (always refused with 914 by `guard_bind`).
    UnratifiedShared { prefix: String, store: String },
}

impl SpeciesOrigin {
    /// True when the identity is strictly scoped to an isolated fixture store.
    pub const fn is_fixture_only(&self) -> bool {
        matches!(self, Self::FixtureOnly { .. })
    }
}

/// §54.2 classification of a `tbp5c-v1` slot or token.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub enum IsomerClass {
    /// Exactly one isomer in scope: `H2`, `H2S`, `NH3`, `C2H6`, `C2H4` (R-ST-3).
    UniqueFormula,
    /// Upstream FrankenSim species pack at `819d36bd96` (`C4H10` = n-butane, R-ST-2).
    FsDefined,
    /// Multi-isomer or non-FS species requiring a FORL-qualified non-formula name (R-ST-4).
    ForlQualified,
    /// Attributed lump (`C4=`, `C5=`, `C8 aromatics`, `coke`, `FAME`, `RD`): never a `SpeciesToken` (R-ST-5).
    Lump,
    /// Solid/material state (elemental S): read as `MaterialStateId`, never a gas `SpeciesToken` (§54.2).
    MaterialState,
}

/// Result of qualifying or reading a `tbp5c-v1` species slot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QualifiedSpecies {
    pub slot: TbpSpecies,
    pub token: SpeciesToken,
    pub class: IsomerClass,
    pub origin: SpeciesOrigin,
    /// Prefix-independent lineage digest (§54.1: renaming `forl-` to `frefine-` leaves this unchanged).
    pub lineage_digest: Digest32,
}

/// §54.2 `SpeciesCrosswalkRow` (pure integer molar mass in ug/mol for C0 determinism).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpeciesCrosswalkRow {
    pub token: SpeciesToken,
    pub origin: SpeciesOrigin,
    pub isomer: IsomerClass,
    pub elements: Vec<(u8, u16)>,
    pub molar_mass_ug_per_mol: u64,
    pub std_state: ReferenceKind,
    pub cas: Option<String>,
}

/// A candidate catalogue entry checked by `guard_bind`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogueEntry {
    pub id: SpeciesToken,
    pub slot: Option<TbpSpecies>,
    pub origin: SpeciesOrigin,
    pub payload_bytes: Vec<u8>,
}

impl CatalogueEntry {
    /// BLAKE3 digest of the full candidate row bytes (used for R-ST-6 byte-equality checks).
    pub fn content_digest(&self) -> Digest32 {
        Digest32::of_content(&self.payload_bytes)
    }

    /// Prefix-independent source lineage digest (§54.1): strips the active prefix string before hashing
    /// (binary-safe byte replacement, never lossy UTF-8).
    pub fn source_lineage_digest(&self, active_prefix: Option<&str>) -> Digest32 {
        let mut enc = Encoder::new();
        enc.field(b"forl.pack-lineage.v1");
        let id_stripped = match active_prefix {
            Some(px) => strip_prefix_stem(self.id.as_str(), px),
            None => self.id.as_str(),
        };
        enc.field(id_stripped.as_bytes());
        let body_norm = match active_prefix {
            Some(px) => {
                let stem = prefix_stem(px).as_bytes();
                let mut dash = Vec::with_capacity(stem.len() + 1);
                dash.extend_from_slice(stem);
                dash.push(b'-');
                let mut dot = Vec::with_capacity(stem.len() + 1);
                dot.extend_from_slice(stem);
                dot.push(b'.');
                let step1 = replace_bytes(&self.payload_bytes, &dash, b"<px>-");
                replace_bytes(&step1, &dot, b"<px>.")
            }
            None => self.payload_bytes.clone(),
        };
        enc.field(&body_norm);
        Digest32::of("forl.pack-lineage.v1", &enc.into_bytes())
    }
}

/// Which store held the colliding bytes when R-ST-6 fires `911 matdb_id_collision`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CollisionSource {
    FsCorpus,
    ForlCatalogue,
}

impl CollisionSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FsCorpus => "fs_corpus",
            Self::ForlCatalogue => "forl_catalogue",
        }
    }
}

/// Typed K0 error for the §54.2 isomer-ID scheme and R-ST-6 collision guard.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IsomerError {
    /// R-ST-1 grammar violation relayed directly from `forl-types` (`511 strict_string_parse`, exit 5).
    InvalidToken(IdError),
    /// R-ST-6 collision (`911 matdb_id_collision`, exit 8, `forl-basis`).
    Collision {
        id: SpeciesToken,
        existing_digest: Digest32,
        candidate_digest: Digest32,
        source: CollisionSource,
    },
    /// §54.1 / OPEN-OWN-02 prefix violation (`914 pack_prefix_unratified`, exit 7, `forl-basis`).
    PrefixUnratified {
        prefix: String,
        store: String,
        reason: String,
    },
    /// Attempt to mint `C4H10`, an R-ST-4 multi-isomer formula, or R1 `forl.i-C4H10` style (`911`, exit 8).
    ForbiddenFormulaMint { token: String, reason: String },
    /// R-ST-5: lumps are never a `SpeciesToken` (`917 lump_bound_as_molecule`, exit 5, `forl-basis`).
    LumpNotSpecies { lump: TbpLump },
    /// §54.2: elemental S is a `MaterialStateId`, not a gas `SpeciesToken` (`917`, exit 5, `forl-basis`).
    MaterialNotSpecies { slot: TbpSpecies },
    /// R-ST-2: slot has no admitted crosswalk row (relayed by crosswalk owner `forl-matdb`/`forl-thermo-bridge`).
    CrosswalkUnresolved { slot: String },
    /// Malformed fixture TSV input passed into bytes-in loader.
    MalformedInventory { line: usize, detail: String },
}

impl From<IdError> for IsomerError {
    fn from(e: IdError) -> Self {
        Self::InvalidToken(e)
    }
}

impl IsomerError {
    /// Convert into a catalogue-verified `forl_types::Refusal`.
    ///
    /// - `InvalidToken` relays `511 strict_string_parse` with `raised_by = "forl-types"`.
    /// - `Collision` and `ForbiddenFormulaMint` raise `911 matdb_id_collision` (`forl-basis`, exit 8).
    /// - `PrefixUnratified` raises `914 pack_prefix_unratified` (`forl-basis`, exit 7) naming `OPEN-OWN-02`.
    /// - `LumpNotSpecies` / `MaterialNotSpecies` raise `917` (`forl-basis`, exit 5).
    /// - `CrosswalkUnresolved` / `MalformedInventory` are not raised directly by `forl-basis` per §60.9.
    pub fn to_refusal(&self) -> Result<Refusal, RefusalAdapterError> {
        match self {
            Self::InvalidToken(id_err) => Refusal::try_from(id_err),
            Self::Collision {
                id,
                existing_digest,
                candidate_digest,
                source,
            } => Refusal::new(
                911,
                None,
                "forl-basis",
                format!(
                    "species id `{}` collides in {} (existing=blake3:{}, candidate=blake3:{})",
                    id.as_str(),
                    source.as_str(),
                    existing_digest,
                    candidate_digest
                ),
            )
            .map_err(RefusalAdapterError::Registry),
            Self::ForbiddenFormulaMint { token, reason } => Refusal::new(
                911,
                None,
                "forl-basis",
                format!("forbidden FORL formula mint `{token}`: {reason}"),
            )
            .map_err(RefusalAdapterError::Registry),
            Self::PrefixUnratified {
                prefix,
                store,
                reason,
            } => Refusal::new(
                914,
                None,
                "forl-basis",
                format!("prefix `{prefix}` for store `{store}` refused (OPEN-OWN-02): {reason}"),
            )
            .map_err(RefusalAdapterError::Registry),
            Self::LumpNotSpecies { lump } => Refusal::new(
                917,
                Some("lump_bound_as_molecule"),
                "forl-basis",
                format!("lump `{lump:?}` is IsomerClass::Lump and never a SpeciesToken (R-ST-5)"),
            )
            .map_err(RefusalAdapterError::Registry),
            Self::MaterialNotSpecies { slot } => Refusal::new(
                917,
                None,
                "forl-basis",
                format!("slot `{slot:?}` is a MaterialStateId, never a gas SpeciesToken (§54.2)"),
            )
            .map_err(RefusalAdapterError::Registry),
            Self::CrosswalkUnresolved { slot } => Err(RefusalAdapterError::Unregistered {
                kind: "CrosswalkUnresolved",
                what: format!(
                    "slot `{slot}` has no crosswalk row (R-ST-2; crosswalk owner raises 916)"
                ),
            }),
            Self::MalformedInventory { line, detail } => Err(RefusalAdapterError::Unregistered {
                kind: "MalformedInventory",
                what: format!("line {line}: {detail}"),
            }),
        }
    }
}

impl fmt::Display for IsomerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidToken(e) => write!(f, "{e}"),
            Self::Collision {
                id,
                existing_digest,
                candidate_digest,
                source,
            } => write!(
                f,
                "FORL-REF-911 matdb_id_collision: `{}` in {} (existing=blake3:{}, candidate=blake3:{})",
                id.as_str(),
                source.as_str(),
                existing_digest,
                candidate_digest
            ),
            Self::PrefixUnratified {
                prefix,
                store,
                reason,
            } => write!(
                f,
                "FORL-REF-914 pack_prefix_unratified: prefix `{prefix}` on `{store}` (OPEN-OWN-02): {reason}"
            ),
            Self::ForbiddenFormulaMint { token, reason } => {
                write!(f, "FORL-REF-911 forbidden formula mint `{token}`: {reason}")
            }
            Self::LumpNotSpecies { lump } => {
                write!(f, "FORL-REF-917 lump_bound_as_molecule: `{lump:?}`")
            }
            Self::MaterialNotSpecies { slot } => {
                write!(
                    f,
                    "FORL-REF-917 material state `{slot:?}` is not a gas species"
                )
            }
            Self::CrosswalkUnresolved { slot } => {
                write!(f, "species crosswalk unresolved for slot `{slot}`")
            }
            Self::MalformedInventory { line, detail } => {
                write!(f, "malformed inventory at line {line}: {detail}")
            }
        }
    }
}

impl std::error::Error for IsomerError {}

/// Canonical §54.2 `IsomerClass` for every `tbp5c-v1` defined species slot.
pub const fn slot_isomer_class(slot: TbpSpecies) -> IsomerClass {
    use TbpSpecies::*;
    match slot {
        Nitrogen | Oxygen | CarbonMonoxide | CarbonDioxide | Water | Methane | Propane
        | NormalButane => IsomerClass::FsDefined,
        Hydrogen | HydrogenSulfide | Ammonia | Ethane | Ethene => IsomerClass::UniqueFormula,
        Propene | Isobutane | Isopentane | NormalPentane | Benzene | Toluene | Mtbe | Ethanol
        | SulfurDioxide => IsomerClass::ForlQualified,
        ElementalSulfur => IsomerClass::MaterialState,
    }
}

/// Canonical §54.2 `IsomerClass` for every `tbp5c-v1` lump slot (always `IsomerClass::Lump`).
pub const fn lump_isomer_class(_lump: TbpLump) -> IsomerClass {
    IsomerClass::Lump
}

/// Reject attempting to treat any `TbpLump` as a `SpeciesToken` (R-ST-5, 917 `lump_bound_as_molecule`).
pub fn reject_lump_as_species(lump: TbpLump) -> IsomerError {
    IsomerError::LumpNotSpecies { lump }
}

/// Canonical upstream FrankenSim `(species_id, pack_name)` for `FsDefined` slots at `819d36bd96`.
pub const fn fs_defined_binding(slot: TbpSpecies) -> Option<(&'static str, &'static str)> {
    use TbpSpecies::*;
    match slot {
        Nitrogen => Some(("N2", "seed-v1/n2")),
        Oxygen => Some(("O2", "seed-v1/o2")),
        CarbonMonoxide => Some(("CO", "seed-v1/co")),
        CarbonDioxide => Some(("CO2", "seed-v1/co2")),
        Water => Some(("H2O", "seed-v1/h2o")),
        Methane => Some(("CH4", "seed-v1/ch4")),
        Propane => Some(("C3H8", "kitchen-v1/lpg-propane")),
        NormalButane => Some(("C4H10", "kitchen-v1/lpg-n-butane")),
        _ => None,
    }
}

/// Map a FrankenSim species ID at `819d36bd96` to its `tbp5c-v1` refining slot (exact byte match).
pub fn fs_id_to_slot(id: &str) -> Option<TbpSpecies> {
    use TbpSpecies::*;
    match id {
        "N2" => Some(Nitrogen),
        "O2" => Some(Oxygen),
        "CO" => Some(CarbonMonoxide),
        "CO2" => Some(CarbonDioxide),
        "H2O" => Some(Water),
        "CH4" => Some(Methane),
        "C3H8" => Some(Propane),
        "C4H10" => Some(NormalButane),
        _ => None,
    }
}

/// Canonical R-ST-3 bare formula token for the five single-isomer slots.
pub const fn unique_formula_token(slot: TbpSpecies) -> Option<&'static str> {
    use TbpSpecies::*;
    match slot {
        Hydrogen => Some("H2"),
        HydrogenSulfide => Some("H2S"),
        Ammonia => Some("NH3"),
        Ethane => Some("C2H6"),
        Ethene => Some("C2H4"),
        _ => None,
    }
}

/// Canonical name-based suffix for `ForlQualified` slots (R-ST-4 / FE-07: never bare formulas
/// and never R1's `n-C4H10` / `i-C4H10`).
pub const fn forl_qualified_name(slot: TbpSpecies) -> Option<&'static str> {
    use TbpSpecies::*;
    match slot {
        Propene => Some("propene"),
        Isobutane => Some("isobutane"),
        Isopentane => Some("isopentane"),
        NormalPentane => Some("n-pentane"),
        Benzene => Some("benzene"),
        Toluene => Some("toluene"),
        Mtbe => Some("mtbe"),
        Ethanol => Some("ethanol"),
        SulfurDioxide => Some("sulfur-dioxide"),
        _ => None,
    }
}

/// Parse a `TbpSpecies` slot from its canonical §14.3 / §54.2 short name or enum name.
pub fn parse_tbp_slot(name: &str) -> Option<TbpSpecies> {
    use TbpSpecies::*;
    match name {
        "H2" | "Hydrogen" => Some(Hydrogen),
        "H2S" | "HydrogenSulfide" => Some(HydrogenSulfide),
        "NH3" | "Ammonia" => Some(Ammonia),
        "H2O" | "Water" => Some(Water),
        "N2" | "Nitrogen" => Some(Nitrogen),
        "O2" | "Oxygen" => Some(Oxygen),
        "CO" | "CarbonMonoxide" => Some(CarbonMonoxide),
        "CO2" | "CarbonDioxide" => Some(CarbonDioxide),
        "C1" | "CH4" | "Methane" => Some(Methane),
        "C2" | "C2H6" | "Ethane" => Some(Ethane),
        "C2=" | "C2H4" | "Ethene" => Some(Ethene),
        "C3" | "C3H8" | "Propane" => Some(Propane),
        "C3=" | "Propene" => Some(Propene),
        "iC4" | "Isobutane" => Some(Isobutane),
        "nC4" | "NormalButane" => Some(NormalButane),
        "iC5" | "Isopentane" => Some(Isopentane),
        "nC5" | "NormalPentane" => Some(NormalPentane),
        "benzene" | "Benzene" => Some(Benzene),
        "toluene" | "Toluene" => Some(Toluene),
        "MTBE" | "Mtbe" => Some(Mtbe),
        "ethanol" | "Ethanol" => Some(Ethanol),
        "S" | "ElementalSulfur" => Some(ElementalSulfur),
        "SO2" | "SulfurDioxide" => Some(SulfurDioxide),
        _ => None,
    }
}

/// True when `prefix` uses any §54.1 banned prefix or legacy identifier.
pub fn is_banned_prefix(prefix: &str) -> bool {
    BANNED_PREFIX_STEMS.iter().any(|stem| {
        prefix == *stem
            || prefix.strip_prefix(stem).is_some_and(|rest| {
                rest.starts_with('-') || rest.starts_with('.') || rest.starts_with('_')
            })
    })
}

fn replace_bytes(haystack: &[u8], needle: &[u8], replacement: &[u8]) -> Vec<u8> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return haystack.to_vec();
    }
    let mut out = Vec::with_capacity(haystack.len());
    let mut i = 0;
    while i < haystack.len() {
        let at_word_start =
            i == 0 || !(haystack[i - 1].is_ascii_alphanumeric() || haystack[i - 1] == b'_');
        if at_word_start
            && i + needle.len() <= haystack.len()
            && &haystack[i..i + needle.len()] == needle
        {
            out.extend_from_slice(replacement);
            i += needle.len();
        } else {
            out.push(haystack[i]);
            i += 1;
        }
    }
    out
}

fn prefix_stem(prefix: &str) -> &str {
    prefix.trim_end_matches(['-', '.'])
}

fn strip_prefix_stem<'a>(token: &'a str, prefix: &str) -> &'a str {
    let stem = prefix_stem(prefix);
    if let Some(rest) = token.strip_prefix(stem)
        && let Some(stripped) = rest.strip_prefix('.').or_else(|| rest.strip_prefix('-'))
    {
        return stripped;
    }
    token
}

/// True when `s` is a bare multi-isomer chemical formula banned from FORL minting by R-ST-4:
/// every C4+ hydrocarbon/heteroatom formula (`C4H10`, `C5H12`, `C6H6`, `C7H8`, `C5H12O`, ...)
/// plus the stricter R-ST-4 set (`C3H6`, `C2H6O`).
pub fn is_forbidden_multi_isomer_formula(s: &str) -> bool {
    if matches!(s, "C3H6" | "C2H6O") {
        return true;
    }
    // Check chemical-formula pattern `C<n>H<m>([ONSCClBrF]<k>)*` where n >= 4.
    let bytes = s.as_bytes();
    if bytes.first() != Some(&b'C') {
        return false;
    }
    let mut i = 1usize;
    let c_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == c_start {
        return false;
    }
    let Ok(c_count) = s[c_start..i].parse::<u32>() else {
        return false;
    };
    if c_count < 4 {
        return false;
    }
    // Remainder must be non-empty uppercase element symbols + optional digits (pure formula).
    if i >= bytes.len() || bytes[i] != b'H' {
        return false;
    }
    while i < bytes.len() {
        let elem = bytes[i];
        if !elem.is_ascii_uppercase() {
            return false;
        }
        i += 1;
        // Single-letter H never takes a lowercase suffix here (prevents matching `C4He`).
        if elem != b'H' && i < bytes.len() && bytes[i].is_ascii_lowercase() {
            i += 1;
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    true
}

/// True when `token` uses R1's rejected formula-qualified spelling (`<px>.i-C4H10`, `<px>.n-C4H10`,
/// `<px>.C4H10`, `<px>.sub.i-C4H10`, `<px>-i-C4H10`, `<px>-C4H10`, etc.).
pub fn is_rejected_r1_formula_spelling(token: &str) -> bool {
    let check_tail = |tail: &str| {
        let tail_core = tail
            .strip_prefix("n-")
            .or_else(|| tail.strip_prefix("i-"))
            .or_else(|| tail.strip_prefix("iso-"))
            .or_else(|| tail.strip_prefix("t-"))
            .or_else(|| tail.strip_prefix("sec-"))
            .unwrap_or(tail);
        is_forbidden_multi_isomer_formula(tail_core)
    };
    if let Some((_, tail)) = token.rsplit_once('.')
        && check_tail(tail)
    {
        return true;
    }
    if let Some((_, tail)) = token.rsplit_once('-')
        && is_forbidden_multi_isomer_formula(tail)
    {
        return true;
    }
    false
}

/// Prefix-independent lineage digest for a `tbp5c-v1` slot (§54.1).
pub fn slot_lineage_digest(slot: TbpSpecies) -> Digest32 {
    let mut enc = Encoder::new();
    enc.field(b"forl.species-lineage.v1");
    enc.field(&[slot as u8]);
    let class_tag: u8 = match slot_isomer_class(slot) {
        IsomerClass::UniqueFormula => 1,
        IsomerClass::FsDefined => 2,
        IsomerClass::ForlQualified => 3,
        IsomerClass::Lump => 4,
        IsomerClass::MaterialState => 5,
    };
    enc.field(&[class_tag]);
    for &(z, count) in slot.formula() {
        enc.field(&[z]);
        enc.field(&count.to_le_bytes());
    }
    Digest32::of("forl.species-lineage.v1", &enc.into_bytes())
}

fn validate_mint_scope(scope: &PrefixScope) -> Result<(String, SpeciesOrigin), IsomerError> {
    match scope {
        PrefixScope::UnratifiedShared { prefix, store } => Err(IsomerError::PrefixUnratified {
            prefix: prefix.clone(),
            store: store.clone(),
            reason: "shared-store mint requires ratified OPEN-OWN-02 owner ruling".into(),
        }),
        PrefixScope::Ratified(ruling) => {
            if ruling.ruling_id != "OPEN-OWN-02" {
                return Err(IsomerError::PrefixUnratified {
                    prefix: ruling.prefix.clone(),
                    store: "shared".into(),
                    reason: format!(
                        "ruling `{}` is not OPEN-OWN-02; shared-store prefix remains unratified",
                        ruling.ruling_id
                    ),
                });
            }
            SpeciesToken::parse(&ruling.prefix)?;
            if is_banned_prefix(&ruling.prefix) {
                return Err(IsomerError::PrefixUnratified {
                    prefix: ruling.prefix.clone(),
                    store: "shared".into(),
                    reason: "prefix is banned by §54.1".into(),
                });
            }
            let stem = prefix_stem(&ruling.prefix);
            if stem.is_empty() {
                return Err(IsomerError::PrefixUnratified {
                    prefix: ruling.prefix.clone(),
                    store: "shared".into(),
                    reason: "empty prefix stem".into(),
                });
            }
            Ok((
                stem.to_string(),
                SpeciesOrigin::ForlMinted {
                    ruling: ruling.clone(),
                },
            ))
        }
        PrefixScope::IsolatedFixture { store, prefix } => {
            if store.as_str().trim().is_empty() {
                return Err(IsomerError::PrefixUnratified {
                    prefix: prefix.clone(),
                    store: "<empty>".into(),
                    reason: "isolated fixture store id must be non-empty".into(),
                });
            }
            SpeciesToken::parse(prefix)?;
            if is_banned_prefix(prefix) {
                return Err(IsomerError::PrefixUnratified {
                    prefix: prefix.clone(),
                    store: store.as_str().to_string(),
                    reason: "prefix is banned by §54.1".into(),
                });
            }
            let stem = prefix_stem(prefix);
            if stem.is_empty() {
                return Err(IsomerError::PrefixUnratified {
                    prefix: prefix.clone(),
                    store: store.as_str().to_string(),
                    reason: "empty prefix stem".into(),
                });
            }
            Ok((
                stem.to_string(),
                SpeciesOrigin::FixtureOnly {
                    store: store.clone(),
                    prefix: prefix.clone(),
                },
            ))
        }
    }
}

/// Qualify a `tbp5c-v1` species slot under `scope` (§54.2 R-ST-1..R-ST-5; FE-07).
///
/// - `FsDefined` slots (`N2, O2, CO, CO2, H2O, CH4, C3H8, C4H10`) return `FsRead` with no prefix
///   ruling needed (even if `scope` is `UnratifiedShared`).
/// - `UniqueFormula` slots (`H2, H2S, NH3, C2H6, C2H4`) mint bare formula tokens under a valid
///   `Ratified(OPEN-OWN-02)` or `IsolatedFixture` scope, refusing `914` on unratified shared stores.
/// - `ForlQualified` slots (`Isobutane`, `Propene`, `Isopentane`, `NormalPentane`, `Benzene`,
///   `Toluene`, `Mtbe`, `Ethanol`, `SulfurDioxide`) mint `<px>.<name>` (e.g. `<px>.isobutane`).
/// - `MaterialState` (`ElementalSulfur`) refuses `917`: it is read as a `MaterialStateId`.
pub fn qualify(slot: TbpSpecies, scope: &PrefixScope) -> Result<QualifiedSpecies, IsomerError> {
    let class = slot_isomer_class(slot);
    let lineage_digest = slot_lineage_digest(slot);
    match class {
        IsomerClass::FsDefined => {
            let (fs_id, pack) = fs_defined_binding(slot).expect("FsDefined slot has FS binding");
            let id = FsSpeciesIdText::parse(fs_id)?;
            let token = id.as_token().clone();
            Ok(QualifiedSpecies {
                slot,
                token,
                class,
                origin: SpeciesOrigin::FsRead {
                    id,
                    fs_rev: FS_REV_PINNED.to_string(),
                    pack: pack.to_string(),
                },
                lineage_digest,
            })
        }
        IsomerClass::UniqueFormula => {
            let (_stem, origin) = validate_mint_scope(scope)?;
            let raw = unique_formula_token(slot).expect("UniqueFormula slot has R-ST-3 token");
            let token = SpeciesToken::parse(raw)?;
            Ok(QualifiedSpecies {
                slot,
                token,
                class,
                origin,
                lineage_digest,
            })
        }
        IsomerClass::ForlQualified => {
            let (stem, origin) = validate_mint_scope(scope)?;
            let name = forl_qualified_name(slot)
                .expect("ForlQualified slot has canonical non-formula name");
            let rendered = format!("{stem}.{name}");
            let token = SpeciesToken::parse(&rendered)?;
            Ok(QualifiedSpecies {
                slot,
                token,
                class,
                origin,
                lineage_digest,
            })
        }
        IsomerClass::MaterialState => Err(IsomerError::MaterialNotSpecies { slot }),
        IsomerClass::Lump => unreachable!("TbpSpecies never has IsomerClass::Lump"),
    }
}

/// Validate an explicit FORL-minted candidate token against R-ST-1, R-ST-3, R-ST-4, and `OPEN-OWN-02`.
///
/// Refuses:
/// - invalid R-ST-1 tokens (`511 strict_string_parse`, `raised_by = "forl-types"`),
/// - any attempt to mint `C4H10`, an FS corpus ID, an R-ST-4 multi-isomer formula (`C3H6`, `C4H10`,
///   `C5H12`, `C6H6`, `C7H8`, `C2H6O`, ...), or R1's `<px>.i-C4H10` / `<px>.n-C4H10` (`911`),
/// - any bare formula token outside R-ST-3's five (`H2`, `H2S`, `NH3`, `C2H6`, `C2H4`),
/// - unratified shared stores or §54.1 banned prefixes (`914`).
pub fn qualify_mint_token(
    raw_candidate: &str,
    slot: TbpSpecies,
    scope: &PrefixScope,
) -> Result<QualifiedSpecies, IsomerError> {
    // 1. R-ST-1 grammar first via forl-types (511 strict_string_parse, never altered).
    let token = SpeciesToken::parse(raw_candidate)?;
    let class = slot_isomer_class(slot);
    if class == IsomerClass::MaterialState {
        return Err(IsomerError::MaterialNotSpecies { slot });
    }
    // 2. FORL never mints C4H10, any FS corpus ID, or any R-ST-4 multi-isomer formula.
    if FS_CORPUS_SPECIES_IDS.contains(&raw_candidate) {
        return Err(IsomerError::ForbiddenFormulaMint {
            token: raw_candidate.to_string(),
            reason: "FORL never mints an upstream FrankenSim species ID (R-ST-2/R-ST-4)".into(),
        });
    }
    if is_forbidden_multi_isomer_formula(raw_candidate) {
        return Err(IsomerError::ForbiddenFormulaMint {
            token: raw_candidate.to_string(),
            reason: "multi-isomer formula requires a FORL-qualified non-formula name (R-ST-4)"
                .into(),
        });
    }
    if is_rejected_r1_formula_spelling(raw_candidate) {
        return Err(IsomerError::ForbiddenFormulaMint {
            token: raw_candidate.to_string(),
            reason: "R1 formula-qualified spelling (`<px>.i-C4H10`/`<px>.n-C4H10`) is not adopted; use name-based `<px>.isobutane` (R-ST-4)".into(),
        });
    }
    // 3. Enforce scope / OPEN-OWN-02 / banned prefixes (914).
    let (stem, origin) = validate_mint_scope(scope)?;
    // 4. Check slot class rules (R-ST-3 vs R-ST-4).
    match class {
        IsomerClass::UniqueFormula => {
            let expected = unique_formula_token(slot).expect("UniqueFormula token");
            if raw_candidate != expected {
                return Err(IsomerError::ForbiddenFormulaMint {
                    token: raw_candidate.to_string(),
                    reason: format!(
                        "slot `{slot:?}` only admits R-ST-3 formula token `{expected}`"
                    ),
                });
            }
        }
        IsomerClass::ForlQualified => {
            let expected_prefix = format!("{stem}.");
            let Some(suffix) = raw_candidate.strip_prefix(&expected_prefix) else {
                return Err(IsomerError::ForbiddenFormulaMint {
                    token: raw_candidate.to_string(),
                    reason: format!(
                        "ForlQualified slot `{slot:?}` must be qualified as `{expected_prefix}<name>` (R-ST-4)"
                    ),
                });
            };
            if suffix.is_empty()
                || !suffix
                    .as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_alphanumeric)
                || is_forbidden_multi_isomer_formula(suffix)
            {
                return Err(IsomerError::ForbiddenFormulaMint {
                    token: raw_candidate.to_string(),
                    reason: format!(
                        "ForlQualified slot `{slot:?}` requires a non-empty, non-formula name after `{expected_prefix}` (R-ST-4)"
                    ),
                });
            }
        }
        IsomerClass::FsDefined => {
            return Err(IsomerError::ForbiddenFormulaMint {
                token: raw_candidate.to_string(),
                reason: format!(
                    "slot `{slot:?}` is FsDefined; read the upstream FS pack rather than minting (R-ST-2)"
                ),
            });
        }
        IsomerClass::MaterialState | IsomerClass::Lump => unreachable!(),
    }
    Ok(QualifiedSpecies {
        slot,
        token,
        class,
        origin,
        lineage_digest: slot_lineage_digest(slot),
    })
}

/// Upstream FrankenSim species-ID inventory loaded from bytes (K0: no IO).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FsIdInventory {
    fs_rev: String,
    entries: BTreeMap<SpeciesToken, (String, Digest32)>,
}

impl FsIdInventory {
    pub fn new(fs_rev: impl Into<String>) -> Self {
        Self {
            fs_rev: fs_rev.into(),
            entries: BTreeMap::new(),
        }
    }

    pub fn fs_rev(&self) -> &str {
        &self.fs_rev
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Insert an upstream FS row; differing bytes under an existing exact ID refuse `911`.
    pub fn insert_bytes(
        &mut self,
        raw_id: &str,
        pack: impl Into<String>,
        row_bytes: &[u8],
    ) -> Result<(), IsomerError> {
        let token = SpeciesToken::parse(raw_id)?;
        let digest = Digest32::of_content(row_bytes);
        if let Some((_, existing)) = self.entries.get(&token) {
            if *existing != digest {
                return Err(IsomerError::Collision {
                    id: token,
                    existing_digest: *existing,
                    candidate_digest: digest,
                    source: CollisionSource::FsCorpus,
                });
            }
            return Ok(());
        }
        self.entries.insert(token, (pack.into(), digest));
        Ok(())
    }

    /// Parse a TSV inventory (`id\tpack\tcanonical_row_bytes`) from bytes (zero IO).
    pub fn from_tsv_bytes(fs_rev: impl Into<String>, bytes: &[u8]) -> Result<Self, IsomerError> {
        let text = std::str::from_utf8(bytes).map_err(|e| IsomerError::MalformedInventory {
            line: 1,
            detail: format!("invalid UTF-8: {e}"),
        })?;
        let mut inv = Self::new(fs_rev);
        for (idx, line) in text.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.splitn(3, '\t').collect();
            if parts.len() != 3 {
                return Err(IsomerError::MalformedInventory {
                    line: idx + 1,
                    detail: "expected 3 tab-separated columns: id, pack, row_bytes".into(),
                });
            }
            inv.insert_bytes(parts[0], parts[1], parts[2].as_bytes())?;
        }
        Ok(inv)
    }

    pub fn get(&self, id: &SpeciesToken) -> Option<(&str, Digest32)> {
        self.entries
            .get(id)
            .map(|(pack, digest)| (pack.as_str(), *digest))
    }

    /// Read an upstream FrankenSim species ID with its FS meaning (R-ST-2: no prefix ruling needed).
    /// `C4H10` resolves to `TbpSpecies::NormalButane` (`FsDefined`, `FsRead`).
    pub fn read_fs_species(&self, raw_id: &str) -> Result<QualifiedSpecies, IsomerError> {
        let fs_id = FsSpeciesIdText::parse(raw_id)?;
        let Some((pack, _)) = self.entries.get(fs_id.as_token()) else {
            return Err(IsomerError::CrosswalkUnresolved {
                slot: raw_id.to_string(),
            });
        };
        let Some(slot) = fs_id_to_slot(fs_id.as_str()) else {
            return Err(IsomerError::CrosswalkUnresolved {
                slot: raw_id.to_string(),
            });
        };
        Ok(QualifiedSpecies {
            slot,
            token: fs_id.as_token().clone(),
            class: IsomerClass::FsDefined,
            origin: SpeciesOrigin::FsRead {
                id: fs_id,
                fs_rev: self.fs_rev.clone(),
                pack: pack.clone(),
            },
            lineage_digest: slot_lineage_digest(slot),
        })
    }
}

/// Cross-store FORL species catalogue checked for byte-equality uniqueness (FE-07 / R-ST-6).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ForlCatalogue {
    entries: BTreeMap<SpeciesToken, Digest32>,
}

impl ForlCatalogue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: &SpeciesToken) -> Option<Digest32> {
        self.entries.get(id).copied()
    }

    /// Guard and insert `entry`; idempotent when identical bytes are re-registered.
    pub fn insert_checked(
        &mut self,
        entry: &CatalogueEntry,
        corpus: &FsIdInventory,
    ) -> Result<(), IsomerError> {
        guard_bind(entry, corpus, self)?;
        self.entries
            .insert(entry.id.clone(), entry.content_digest());
        Ok(())
    }
}

/// R-ST-6 byte-equality collision guard & OPEN-OWN-02 prefix gate at bind time.
///
/// - Unratified shared-store entries or §54.1 banned prefixes refuse `914 pack_prefix_unratified`.
/// - An entry whose exact byte `SpeciesToken` matches an entry in `corpus` or `catalogue` is
///   accepted iff its full row content digest is identical; differing bytes refuse `911
///   matdb_id_collision`.
/// - Case is never folded (`c4h10` and `C4H10` are distinct tokens).
pub fn guard_bind(
    candidate: &CatalogueEntry,
    corpus: &FsIdInventory,
    catalogue: &ForlCatalogue,
) -> Result<(), IsomerError> {
    // 1. Check origin provenance & minting / prefix rules before allowing any bind.
    let is_forl_origin = match &candidate.origin {
        SpeciesOrigin::FsRead { id, .. } => {
            if candidate.id != *id.as_token() || corpus.get(&candidate.id).is_none() {
                return Err(IsomerError::CrosswalkUnresolved {
                    slot: candidate.id.as_str().to_string(),
                });
            }
            false
        }
        SpeciesOrigin::UnratifiedShared { prefix, store } => {
            return Err(IsomerError::PrefixUnratified {
                prefix: prefix.clone(),
                store: store.clone(),
                reason: "shared-store mint requires ratified OPEN-OWN-02 owner ruling".into(),
            });
        }
        SpeciesOrigin::ForlMinted { ruling } => {
            if ruling.ruling_id != "OPEN-OWN-02" {
                return Err(IsomerError::PrefixUnratified {
                    prefix: ruling.prefix.clone(),
                    store: "shared".into(),
                    reason: format!(
                        "ruling `{}` is not OPEN-OWN-02; shared-store prefix remains unratified",
                        ruling.ruling_id
                    ),
                });
            }
            SpeciesToken::parse(&ruling.prefix)?;
            if prefix_stem(&ruling.prefix).is_empty()
                || is_banned_prefix(&ruling.prefix)
                || is_banned_prefix(candidate.id.as_str())
            {
                return Err(IsomerError::PrefixUnratified {
                    prefix: ruling.prefix.clone(),
                    store: "shared".into(),
                    reason: "prefix is empty or banned by §54.1".into(),
                });
            }
            true
        }
        SpeciesOrigin::FixtureOnly { store, prefix } => {
            if store.as_str().trim().is_empty() {
                return Err(IsomerError::PrefixUnratified {
                    prefix: prefix.clone(),
                    store: "<empty>".into(),
                    reason: "isolated fixture store id must be non-empty".into(),
                });
            }
            SpeciesToken::parse(prefix)?;
            if prefix_stem(prefix).is_empty()
                || is_banned_prefix(prefix)
                || is_banned_prefix(candidate.id.as_str())
            {
                return Err(IsomerError::PrefixUnratified {
                    prefix: prefix.clone(),
                    store: store.as_str().to_string(),
                    reason: "prefix is empty or banned by §54.1".into(),
                });
            }
            true
        }
    };

    // 2. Exact byte-equality collision check against upstream FS corpus (no case folding).
    let candidate_digest = candidate.content_digest();
    if let Some((_, existing_digest)) = corpus.get(&candidate.id)
        && existing_digest != candidate_digest
    {
        return Err(IsomerError::Collision {
            id: candidate.id.clone(),
            existing_digest,
            candidate_digest,
            source: CollisionSource::FsCorpus,
        });
    }

    // 3. Exact byte-equality collision check against FORL catalogue (cross-store uniqueness).
    if let Some(existing_digest) = catalogue.get(&candidate.id)
        && existing_digest != candidate_digest
    {
        return Err(IsomerError::Collision {
            id: candidate.id.clone(),
            existing_digest,
            candidate_digest,
            source: CollisionSource::ForlCatalogue,
        });
    }

    // 4. For FORL-minted or fixture entries, enforce R-ST-4 (no bare multi-isomer formulas or R1
    //    formula-qualified spellings) and §54.2 MaterialState guard (elemental S is never a gas species).
    if is_forl_origin {
        if candidate.slot == Some(TbpSpecies::ElementalSulfur) {
            return Err(IsomerError::MaterialNotSpecies {
                slot: TbpSpecies::ElementalSulfur,
            });
        }
        if is_forbidden_multi_isomer_formula(candidate.id.as_str())
            || is_rejected_r1_formula_spelling(candidate.id.as_str())
        {
            return Err(IsomerError::ForbiddenFormulaMint {
                token: candidate.id.as_str().to_string(),
                reason: "FORL catalogue entries must not bind bare multi-isomer formulas or R1 formula spellings (R-ST-4)".into(),
            });
        }
    }

    Ok(())
}

/// Parse a catalogue TSV fixture (`id\tslot\torigin_kind\tscope_ref\tprefix\trow_bytes`) from bytes.
pub fn parse_catalogue_tsv_bytes(bytes: &[u8]) -> Result<Vec<CatalogueEntry>, IsomerError> {
    let text = std::str::from_utf8(bytes).map_err(|e| IsomerError::MalformedInventory {
        line: 1,
        detail: format!("invalid UTF-8: {e}"),
    })?;
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(6, '\t').collect();
        if parts.len() != 6 {
            return Err(IsomerError::MalformedInventory {
                line: idx + 1,
                detail: "expected 6 tab-separated columns: id, slot, origin_kind, scope_ref, prefix, row_bytes".into(),
            });
        }
        let id = SpeciesToken::parse(parts[0])?;
        let slot = if parts[1] == "-" || parts[1].is_empty() {
            None
        } else {
            Some(
                parse_tbp_slot(parts[1]).ok_or_else(|| IsomerError::CrosswalkUnresolved {
                    slot: parts[1].to_string(),
                })?,
            )
        };
        let origin = match parts[2] {
            "fs_read" => SpeciesOrigin::FsRead {
                id: FsSpeciesIdText::parse(parts[0])?,
                fs_rev: FS_REV_PINNED.to_string(),
                pack: parts[3].to_string(),
            },
            "shared_unratified" => SpeciesOrigin::UnratifiedShared {
                prefix: parts[4].to_string(),
                store: parts[3].to_string(),
            },
            "shared_ratified" => SpeciesOrigin::ForlMinted {
                ruling: OwnerRulingRef {
                    ruling_id: parts[3].to_string(),
                    prefix: parts[4].to_string(),
                    adr_digest: Digest32::of_content(parts[3].as_bytes()),
                },
            },
            "isolated_fixture" => SpeciesOrigin::FixtureOnly {
                store: FixtureStoreId::new(parts[3]),
                prefix: parts[4].to_string(),
            },
            other => {
                return Err(IsomerError::MalformedInventory {
                    line: idx + 1,
                    detail: format!("unknown origin_kind `{other}`"),
                });
            }
        };
        out.push(CatalogueEntry {
            id,
            slot,
            origin,
            payload_bytes: parts[5].as_bytes().to_vec(),
        });
    }
    Ok(out)
}
