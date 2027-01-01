//! Withhold a fifth of a table's records by hash, before anybody writes a parser for its source (RC-20.1; plan §49.8,
//! stratum 3b). The family is the Bureau of Mines crude oil analyses, `SRC:ASY-15`.
//!
//! The custodian runs `seal` over a table that holds one record per sample. The withheld records go to the custody
//! store and the rest to the authoring store. `seal` prints the public record: digests and counts, never an id, a salt
//! or a path. Two timestamp authorities then stamp that record (`scripts/holdout/seal_ledger.py`).
//!
//! An author runs `view` with the public record and the authoring store. It recomputes the commitment, opens the
//! authoring view, reads it, and shows that a read outside it is refused.
//!
//! Anybody runs `stamped` with an entry of `holdouts/`. It checks both tokens with forl-ingest's own verifier and says whether the
//! seal counts for a parser whose first commit is at BEFORE.
//!
//! The custodian runs `audit` with the salt and the table. It recomputes the partition, re-hashes custody, tries to
//! read the withheld records from the authoring side, and looks for withheld ids in the authoring table.
//!
//! ```text
//! seal_records seal  TABLE COLUMN digits|alnum MIN MAX VINTAGE SALT CUSTODY AUTHORING
//! seal_records view  RECORD AUTHORING
//! seal_records stamped SEAL_JSON FORMAT_JSON RECEIPTS BEFORE
//! seal_records audit RECORD AUTHORING TABLE COLUMN digits|alnum MIN MAX SALT CUSTODY
//! ```
//!
//! CUSTODY and AUTHORING are directories that `seal` creates. Exit: 0 done; 1 refused, with the reason on stderr.

use forl_ingest::{
    AuthoringView, DEFAULT_WITHHELD_PER_MILLE, HoldoutPayload, HoldoutStores, IdCharset, IdShape,
    IdWidth, Manifest, ManifestEntry, PartitionRule, SealOutcome, SealRecord, SealSalt, SealSpec,
    TIME_STAMP_VERIFIER, TimestampPolicy, TimestampReceipt, Withholding, seal, universe,
    verify_unseal,
};
use forl_src::{
    Digest32, JsonValue, RightsLabel, SimDurationNs, SourceCatalog, SourceId, VintageId,
    parse_utc_instant,
};
use forl_store::{CasRef, Journal, installed_phase};
use std::{collections::BTreeMap, collections::BTreeSet, error::Error, fs, path::Path};

type Outcome<T> = Result<T, Box<dyn Error>>;

const FAMILY: &str = "open assays: SRC:ASY-15";
const SOURCE: &str = "SRC:ASY-15";
const LOCATOR: &str = "WK0-09 ASY-15 records";
const ID_KIND: &str = "sample_id";
const PRECEDES: &str = "RC-20.2";
const CUSTODY: &str = "operator custody store";
const FORMAT: &str = "forl.holdout.seal.v1";
/// In custody only: the address of the withheld records.
const NOTE: &str = "withheld.txt";

fn main() -> Outcome<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [
            "seal",
            table,
            column,
            charset,
            min,
            max,
            vintage,
            salt,
            custody,
            authoring,
        ] => print!(
            "{}",
            seal_table(
                &Keyed::read(table, column, charset, min, max)?,
                &VintageId::parse(vintage)?,
                &read_salt(salt)?,
                (&create(custody)?, &Path::new(custody).join(NOTE)),
                &create(authoring)?,
            )?
        ),
        ["view", record, authoring] => {
            let public = Public::read(record)?;
            let (records, bytes) = public.author(&open(authoring)?)?;
            println!(
                "commitment {}: an author reads {records} records in {bytes} bytes; a read outside is refused",
                public.record.commitment()
            );
        }
        ["stamped", entry, format, receipts, before] => {
            let stamped = fs::read(entry)?;
            let entry = json(&stamped)?;
            let mut public = Public::of(text(&entry, "record")?)?;
            let starts = parse_utc_instant(before).ok_or("BEFORE is no time in UTC")?;
            let format = json(&fs::read(format)?)?;
            let Some(JsonValue::Array(authorities)) = format.get("tsas") else {
                return Err("the format names no authorities".into());
            };
            let commitment = public.record.commitment();
            for authority in authorities.iter().take(2) {
                let id = text(authority, "id")?;
                public.record.timestamps.push(TimestampReceipt::check(
                    id,
                    &fs::read(Path::new(receipts).join(format!("{id}.tsr")))?,
                    &stamped,
                    commitment,
                    text(authority, "anchor_spki_sha256")?.parse()?,
                    seconds(text(authority, "accuracy_fallback_s")?)?,
                )?);
            }
            let policy = TimestampPolicy::TwoIndependentTsa;
            public
                .record
                .counts(policy, &[TIME_STAMP_VERIFIER], starts)?;
            println!(
                "commitment {commitment}: two authorities stamped it before {before}, by {TIME_STAMP_VERIFIER}"
            );
        }
        [
            "audit",
            record,
            authoring,
            table,
            column,
            charset,
            min,
            max,
            salt,
            custody,
        ] => {
            let keyed = Keyed::read(table, column, charset, min, max)?;
            Public::read(record)?.audit(
                &keyed,
                &read_salt(salt)?,
                (&open(custody)?, &Path::new(custody).join(NOTE)),
                &open(authoring)?,
            )?;
            println!("audit passed");
        }
        _ => return Err("usage: see the head of seal_records.rs".into()),
    }
    Ok(())
}

fn json(bytes: &[u8]) -> Outcome<JsonValue> {
    JsonValue::parse(std::str::from_utf8(bytes)?).map_err(|error| format!("{error:?}").into())
}

fn text<'a>(object: &'a JsonValue, name: &str) -> Outcome<&'a str> {
    let text = object.get(name).and_then(JsonValue::as_str);
    text.ok_or_else(|| format!("there is no text `{name}`").into())
}

fn seconds(whole: &str) -> Outcome<SimDurationNs> {
    let ns = i64::from(whole.parse::<u32>()?).checked_mul(1_000_000_000);
    Ok(SimDurationNs(ns.ok_or("too many seconds")?))
}

/// The custodian's table and the column that names each record's sample.
struct Keyed {
    bytes: Vec<u8>,
    column: &'static str,
    shape: IdShape,
}

impl Keyed {
    fn read(table: &str, column: &str, charset: &str, min: &str, max: &str) -> Outcome<Self> {
        Ok(Self {
            bytes: fs::read(table)?,
            column: column.to_owned().leak(),
            shape: IdShape {
                kind: ID_KIND,
                charset: match charset {
                    "digits" => IdCharset::Digits,
                    "alnum" => IdCharset::UpperAlnum,
                    other => return Err(format!("no id is made of `{other}`").into()),
                },
                width: IdWidth::Between(min.parse()?, max.parse()?),
            },
        })
    }

    fn payload<'a>(
        &'a self,
        source: &'a SourceId,
        vintage: &'a VintageId,
        rights: &'a RightsLabel,
    ) -> HoldoutPayload<'a> {
        HoldoutPayload {
            locator: LOCATOR,
            source,
            vintage,
            rights,
            bytes: &self.bytes,
            withholding: Withholding::Records {
                column: self.column,
                shape: self.shape,
            },
        }
    }
}

/// Seal the table and return the public record.
fn seal_table(
    table: &Keyed,
    vintage: &VintageId,
    salt: &SealSalt,
    (custody, note): (&Journal, &Path),
    authoring: &Journal,
) -> Outcome<String> {
    let (source, rights) = source()?;
    let payloads = [table.payload(&source, vintage, &rights)];
    let samples = universe(&payloads)?.len();
    let rule = PartitionRule::sealed_hash(ID_KIND, DEFAULT_WITHHELD_PER_MILLE, salt);
    let spec = SealSpec {
        family: FAMILY,
        rule,
        salt: Some(salt),
        precedes: PRECEDES,
        custody: CUSTODY,
    };
    let sealed = match seal(&spec, &payloads, HoldoutStores { custody, authoring })? {
        SealOutcome::Sealed(sealed) => sealed,
        SealOutcome::Gap(gap) => return Err(format!("{}: {}", gap.family, gap.reason).into()),
    };
    let side = |manifest: &Manifest| -> Outcome<(CasRef, usize)> {
        let entry = manifest.get(LOCATOR).ok_or("the seal lost its table")?;
        Ok((entry.blob, entry.records.ok_or("the seal split no table")?))
    };
    let ((view, kept), (hidden, withheld)) = (side(&sealed.authoring)?, side(&sealed.custody)?);
    fs::write(note, format!("{} {}\n", hidden.digest, hidden.len))?;
    let record = &sealed.record;
    let PartitionRule::SealedHash {
        per_mille,
        salt_commitment,
        ..
    } = &record.rule
    else {
        return Err("the rule is not a sealed hash".into());
    };
    let withheld_samples = (samples * usize::from(*per_mille)).div_ceil(1000);
    Ok(format!(
        "format {FORMAT}\n\
         family {FAMILY}\n\
         source {SOURCE}\n\
         vintage {vintage}\n\
         precedes {PRECEDES}\n\
         custody {CUSTODY}\n\
         id {ID_KIND}\n\
         withheld_per_mille {per_mille}\n\
         samples {samples}\n\
         samples_withheld {withheld_samples}\n\
         records_withheld {withheld}\n\
         records_released {kept}\n\
         salt_commitment {salt_commitment}\n\
         universe {}\n\
         withheld_samples_digest {}\n\
         sealed_manifest {}\n\
         authoring_manifest {}\n\
         authoring_blob {}\n\
         authoring_bytes {}\n\
         commitment {}\n",
        record.universe,
        record.withheld_keys,
        record.sealed_manifest,
        record.authoring_manifest,
        view.digest,
        view.len,
        record.commitment(),
        vintage = vintage.as_str(),
    ))
}

/// The published record, read back. Its commitment is recomputed from its fields.
struct Public {
    record: SealRecord,
    manifest: Manifest,
    released: usize,
    withheld: usize,
}

impl Public {
    fn read(path: &str) -> Outcome<Self> {
        Self::of(&fs::read_to_string(path)?)
    }

    fn of(text: &str) -> Outcome<Self> {
        let mut fields = BTreeMap::new();
        for line in text.lines() {
            let (name, value) = line.split_once(' ').ok_or("a line has no value")?;
            if fields.insert(name, value).is_some() {
                return Err(format!("`{name}` is given twice").into());
            }
        }
        let field = |name: &str| {
            fields
                .get(name)
                .copied()
                .ok_or_else(|| format!("the record has no `{name}`"))
        };
        for (name, expected) in [
            ("format", FORMAT),
            ("family", FAMILY),
            ("source", SOURCE),
            ("precedes", PRECEDES),
            ("custody", CUSTODY),
            ("id", ID_KIND),
        ] {
            if field(name)? != expected {
                return Err(format!("`{name}` is not `{expected}`").into());
            }
        }
        let digest = |name: &str| -> Outcome<Digest32> { Ok(field(name)?.parse()?) };
        let (source, rights) = source()?;
        let vintage = VintageId::parse(field("vintage")?)?;
        let released = field("records_released")?.parse()?;
        let record = SealRecord {
            family: FAMILY,
            sources: BTreeSet::from([source.clone()]),
            vintages: BTreeSet::from([vintage.clone()]),
            rule: PartitionRule::SealedHash {
                id_kind: ID_KIND,
                per_mille: field("withheld_per_mille")?.parse()?,
                salt_commitment: digest("salt_commitment")?,
            },
            universe: digest("universe")?,
            withheld_keys: digest("withheld_samples_digest")?,
            sealed_manifest: digest("sealed_manifest")?,
            authoring_manifest: digest("authoring_manifest")?,
            custody: CUSTODY.to_owned(),
            precedes: PRECEDES,
            timestamps: Vec::new(),
        };
        if record.commitment() != digest("commitment")? {
            return Err("the record's fields do not give its commitment".into());
        }
        let manifest = Manifest::of([ManifestEntry {
            locator: LOCATOR.to_owned(),
            source,
            vintage,
            rights,
            blob: CasRef {
                digest: digest("authoring_blob")?,
                len: field("authoring_bytes")?.parse()?,
            },
            records: Some(released),
        }])?;
        Ok(Self {
            record,
            manifest,
            released,
            withheld: field("records_withheld")?.parse()?,
        })
    }

    /// What an author can do: read the released records, and nothing else.
    fn author(&self, authoring: &Journal) -> Outcome<(usize, usize)> {
        let mut view = AuthoringView::open(&self.record, &self.manifest, authoring)?;
        let bytes = view.read(LOCATOR)?.len();
        let outside = self.record.sealed_manifest;
        if view.read_blob(outside).is_ok() || view.refused().len() != 1 {
            return Err("a read outside the authoring view was not refused".into());
        }
        Ok((self.released, bytes))
    }

    /// What the custodian can show: this seal is the one that the salt gives over this table, custody is whole, and
    /// the authoring side holds no withheld record.
    fn audit(
        &self,
        table: &Keyed,
        salt: &SealSalt,
        (custody, note): (&Journal, &Path),
        authoring: &Journal,
    ) -> Outcome<()> {
        self.author(authoring)?;
        let (source, rights) = source()?;
        let vintage = self.record.vintages.first().ok_or("no vintage")?;
        let ids = universe(&[table.payload(&source, vintage, &rights)])?;
        let partition = self.record.rule.partition(&ids, Some(salt))?;
        let note = fs::read_to_string(note)?;
        let (digest, len) = note
            .trim()
            .split_once(' ')
            .ok_or("custody's note is damaged")?;
        let blob = CasRef {
            digest: digest.parse()?,
            len: len.parse()?,
        };
        let sealed = Manifest::of([ManifestEntry {
            locator: LOCATOR.to_owned(),
            source,
            vintage: vintage.clone(),
            rights,
            blob,
            records: Some(self.withheld),
        }])?;
        verify_unseal(&self.record, Some(salt), &ids, &sealed, custody)?;
        let mut view = AuthoringView::open(&self.record, &self.manifest, authoring)?;
        if view.read_blob(blob.digest).is_ok() || authoring.blobs().read(blob).is_ok() {
            return Err("the withheld records can be read from the authoring side".into());
        }
        let released = Keyed {
            bytes: view.read(LOCATOR)?,
            ..*table
        };
        let (source, rights) = self::source()?;
        if universe(&[released.payload(&source, vintage, &rights)])? != *partition.authoring() {
            return Err(
                "the released table's samples are not the ones that the rule releases".into(),
            );
        }
        // An id may also stand in another cell, such as a remark. That is for the custodian to judge.
        let cells: BTreeSet<&str> = std::str::from_utf8(&released.bytes)?
            .split([',', '\n', '\r', '"'])
            .map(str::trim)
            .collect();
        let named = partition
            .withheld()
            .iter()
            .filter(|id| cells.contains(id.as_str()))
            .count();
        println!("withheld ids that some released cell also spells: {named}");
        Ok(())
    }
}

/// The source and its rights label, from the catalogue: sealing changes neither.
fn source() -> Outcome<(SourceId, RightsLabel)> {
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let catalogue = SourceCatalog::load(&registries, installed_phase(&registries)?)?;
    let source = SourceId::parse(SOURCE)?;
    let rights = catalogue
        .row(&source)?
        .rights()
        .ok_or("the catalogue states no rights for this source")?
        .label();
    Ok((source, rights))
}

fn read_salt(path: &str) -> Outcome<SealSalt> {
    let bytes: [u8; 32] = fs::read(path)?
        .try_into()
        .map_err(|_| "a salt has 32 bytes")?;
    Ok(SealSalt::from_bytes(bytes))
}

fn create(root: &str) -> Outcome<Journal> {
    fs::create_dir(root)?;
    Ok(Journal::create(Path::new(root))?)
}

fn open(root: &str) -> Outcome<Journal> {
    Ok(Journal::open(Path::new(root))?)
}
