//! What the rights firewall says to one question, for `scripts/e2e/bd_035_rights.sh`. The rows are those of the repository's
//! own registers; only the grants, the terms pages and the guard's answers are made up, and each line says which.
//!
//! - `catalogue REGISTRIES` reads `sources.toml` and counts its rows by tier.
//! - `archive REGISTRIES` reads `archive_snapshots.toml`.
//! - `derive KIND REGISTRIES SOURCE...` makes a `pack`, a `fit` or a `redistribute`d derivative of these sources.
//! - `publish GUARD REGISTRIES SOURCE` releases something derived from the source, with its notice and an open grant. GUARD says
//!   what the publication guard answers: `pass` or `refuse`.
//! - `use WHO ACTION BASIS PAGE REGISTRIES SOURCE` asks for one act. WHO is `rights-review`, who holds the quarantine default of
//!   every row with unknown terms, or another tenant. BASIS is what else is on file for the source: `none`; `law`, a grant of
//!   every act to everybody; or `terms`, a grant of every act to `analysis-tenant` by the terms page. PAGE is `same`, or
//!   `changed` if the page reads otherwise now.
//!
//! Exit 0 with one line of JSON, or the exit code of the refusal with its code, or 1 if something else is wrong.

use forl_src::{
    ArchiveError, ArchiveRegister, ArtifactScope, ArtifactType, CatalogueError, DerivationKind,
    Digest32, GrantBasis, GrantContext, GrantSpec, Grantee, JsonValue, LicenceObligation,
    PublicRelease, PublicationVerdict, Refusal, ReleaseInput, ReleaseUse, Revocability,
    RightsLabel, RightsOps, RightsRefusal, SourceCatalog, SourceId, StatuteRef, TenantId,
    Territories, UseAction, UseDecision, UseGrant, UseGrantId, UsePurpose, UseRefusal, UseRequest,
    UtcInstant, VintageId,
};
use forl_store::installed_phase;
use forl_types::{GuardCheck, GuardVerdict, LaneTag};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::Path,
    process::ExitCode,
};

type Failure = Box<dyn Error>;
type Answer = Vec<(&'static str, JsonValue)>;

/// When everything here happens, and since when the grants hold.
const NOW: UtcInstant = UtcInstant(1_798_000_000_000_000_000);
const SINCE: UtcInstant = UtcInstant(1_796_000_000_000_000_000);
const REVIEWER: &str = "rights-review";
const ANALYST: &str = "analysis-tenant";

fn text(text: impl ToString) -> JsonValue {
    JsonValue::String(text.to_string())
}

fn number(number: usize) -> JsonValue {
    JsonValue::Number(number.to_string())
}

fn catalogue(registries: &str) -> Result<SourceCatalog, Failure> {
    let folder = Path::new(registries);
    Ok(SourceCatalog::load(folder, installed_phase(folder)?)?)
}

fn sources(catalogue: &SourceCatalog) -> Answer {
    let mut tiers: BTreeMap<String, usize> = BTreeMap::new();
    for row in catalogue.iter() {
        let tier = row
            .rights()
            .map_or("none".into(), |rights| format!("{:?}", rights.tier));
        *tiers.entry(tier).or_default() += 1;
    }
    let tiers = tiers.into_iter().map(|(tier, rows)| (tier, number(rows)));
    let unverified = catalogue.iter().filter(|row| row.terms_unverified());
    vec![
        ("rows", number(catalogue.len())),
        ("tiers", JsonValue::Object(tiers.collect())),
        ("terms_unverified", number(unverified.count())),
        ("classifier", text(catalogue.classifier())),
        ("input_digest", text(catalogue.content())),
    ]
}

fn archive(registries: &str) -> Result<Answer, Failure> {
    let folder = Path::new(registries);
    // The fixtures hold this one register and no phases, and they are of week 0.
    let phase = installed_phase(folder).unwrap_or(forl_store::Milestone::Wk0);
    let register = ArchiveRegister::load(folder, phase)?;
    let rows = register.iter().map(|row| {
        let parts = row.parts.iter().map(|part| text(&part.part)).collect();
        let said = vec![
            ("status".to_owned(), text(format!("{:?}", row.status))),
            ("parts".to_owned(), JsonValue::Array(parts)),
        ];
        (row.snapshot_id.to_string(), JsonValue::Object(said))
    });
    Ok(vec![
        ("snapshots", JsonValue::Object(rows.collect())),
        ("input_digest", text(register.content())),
    ])
}

fn label(catalogue: &SourceCatalog, source: &str) -> Result<RightsLabel, Failure> {
    let row = catalogue.row(&SourceId::parse(source)?)?;
    let rights = row
        .rights()
        .ok_or_else(|| format!("{source} carries no data"))?;
    Ok(rights.label())
}

fn said_of(label: &RightsLabel) -> Answer {
    let licences = label.licences.iter().map(text).collect();
    let sources = label.sources.iter().map(text).collect();
    vec![
        ("licences", JsonValue::Array(licences)),
        ("sources", JsonValue::Array(sources)),
    ]
}

fn derive(kind: &str, catalogue: &SourceCatalog, from: &[&str]) -> Result<Answer, Failure> {
    let kind = match kind {
        "pack" => DerivationKind::Pack,
        "fit" => DerivationKind::Fit,
        "redistribute" => DerivationKind::RedistributeDerived,
        other => return Err(format!("no kind of derivation: {other}").into()),
    };
    let labels = from.iter().map(|source| label(catalogue, source));
    let labels = labels.collect::<Result<Vec<_>, _>>()?;
    let labels: Vec<&RightsLabel> = labels.iter().collect();
    Ok(said_of(&RightsLabel::derive(kind, &labels)?))
}

/// A grant of every act on the source, which rests on its law (`law`) or on its terms page (`terms`).
fn granted(source: &SourceId, basis: &str, page: Digest32) -> Result<UseGrant, Failure> {
    let (grantee, basis, revocability) = match basis {
        "law" => (
            Grantee::EveryTenant,
            GrantBasis::PublicDomain(StatuteRef::parse("17-usc-105")?),
            Revocability::Irrevocable,
        ),
        "terms" => (
            Grantee::Tenant(TenantId::parse(ANALYST)?),
            GrantBasis::PublishedTerms { snapshot: page },
            Revocability::RevocableOnNotice,
        ),
        other => return Err(format!("no basis of a grant: {other}").into()),
    };
    Ok(UseGrant::new(GrantSpec {
        id: UseGrantId::parse("on-file")?,
        grantee,
        source: source.clone(),
        scope: ArtifactScope::whole_source(ArtifactType::Bytes),
        actions: UseAction::ALL.into_iter().collect(),
        purposes: UsePurpose::ALL.into_iter().collect(),
        valid_from: SINCE,
        valid_until: None,
        territory: Territories::Any,
        conditions: BTreeSet::new(),
        basis,
        evidence: Vec::new(),
        revocability,
    })?)
}

struct Guard(bool);
impl GuardCheck for Guard {
    fn check(&self, _: LaneTag, _: &RightsLabel) -> GuardVerdict {
        if self.0 {
            return GuardVerdict::Pass;
        }
        let reason = "made up by rights_cases: an archetype's value about a named site".into();
        GuardVerdict::Refused { reason }
    }
}

fn publish(guard: &str, catalogue: &SourceCatalog, source: &str) -> Result<Answer, Failure> {
    let guard = match guard {
        "pass" => Guard(true),
        "refuse" => Guard(false),
        other => return Err(format!("no answer of a guard: {other}").into()),
    };
    let label = label(catalogue, source)?;
    let source = SourceId::parse(source)?;
    let notices = label
        .obligations()?
        .into_iter()
        .filter_map(|one| match one {
            LicenceObligation::Attribution(notice) => Some(notice),
            _ => None,
        });
    let notices: BTreeSet<_> = notices.collect();
    let grants = [granted(&source, "law", Digest32::of_content(b""))?];
    let inputs = [ReleaseInput {
        source,
        vintage: VintageId::parse("2026-11")?,
        series: None,
        artifact: ArtifactType::Bytes,
        raw: false,
        observed_terms: None,
    }];
    let publisher = TenantId::parse("forl")?;
    let release = PublicRelease {
        lane: LaneTag::PublicObserved,
        licence: None,
        rendered_notices: &notices,
        uses: Some(ReleaseUse {
            grants: &grants,
            revocations: &[],
            tenant: &publisher,
            purpose: UsePurpose::Research,
            territory: None,
            at: NOW,
            inputs: &inputs,
        }),
    };
    match label.publication_verdict(&release, &guard) {
        PublicationVerdict::Publishable => Ok(said_of(&label)),
        PublicationVerdict::Refused(refusal) => Err(refusal.into()),
    }
}

fn ask(words: [&str; 4], catalogue: &SourceCatalog, source: &str) -> Result<Answer, Failure> {
    let [who, action, basis, page] = words;
    let wanted = UseAction::ALL
        .into_iter()
        .find(|one| format!("{one:?}") == action);
    let action = wanted.ok_or_else(|| format!("no act: {action}"))?;
    let source = SourceId::parse(source)?;
    let (classified, otherwise) = (
        Digest32::of_content(b"terms page, as classified"),
        Digest32::of_content(b"terms page, footer edited"),
    );
    let observed = match page {
        "same" => classified,
        "changed" => otherwise,
        other => return Err(format!("no terms page: {other}").into()),
    };
    let mut grants = catalogue.quarantine_capture_grants(&TenantId::parse(REVIEWER)?, SINCE)?;
    if basis != "none" {
        grants.push(granted(&source, basis, classified)?);
    }
    let request = UseRequest {
        tenant: &TenantId::parse(who)?,
        source: &source,
        vintage: &VintageId::parse("2026-11")?,
        action,
        purpose: UsePurpose::Research,
        at: NOW,
        series: None,
        territory: None,
        artifact: ArtifactType::Bytes,
    };
    let context = GrantContext {
        observed_terms: Some(&observed),
        revocations: &[],
    };
    match catalogue.decide(&grants, &request, &context)? {
        UseDecision::Permit { grant, output } => {
            let mut said = said_of(&output);
            said.push(("grant", text(grant)));
            Ok(said)
        }
        UseDecision::Refuse(refusal) => Err(refusal.into()),
    }
}

fn run(words: &[&str]) -> Result<Answer, Failure> {
    match *words {
        ["catalogue", registries] => Ok(sources(&catalogue(registries)?)),
        ["archive", registries] => archive(registries),
        ["derive", kind, registries, ref from @ ..] if !from.is_empty() => {
            derive(kind, &catalogue(registries)?, from)
        }
        ["publish", guard, registries, source] => publish(guard, &catalogue(registries)?, source),
        ["use", who, action, basis, page, registries, source] => {
            ask([who, action, basis, page], &catalogue(registries)?, source)
        }
        _ => Err(
            "usage: rights_cases catalogue|archive|derive|publish|use ... (see the file's head)"
                .into(),
        ),
    }
}

fn refusal(failure: &Failure) -> Option<Refusal> {
    let refusal = if let Some(error) = failure.downcast_ref::<RightsRefusal>() {
        error.to_refusal()
    } else if let Some(error) = failure.downcast_ref::<UseRefusal>() {
        error.to_refusal()
    } else if let Some(error) = failure.downcast_ref::<CatalogueError>() {
        error.to_refusal()
    } else {
        failure.downcast_ref::<ArchiveError>()?.to_refusal()
    };
    refusal.ok()
}

fn say(line: Answer) {
    let line = line
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value));
    println!("{}", JsonValue::Object(line.collect()).render());
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let failure = match run(&words) {
        Ok(answer) => {
            say(answer);
            return ExitCode::SUCCESS;
        }
        Err(failure) => failure,
    };
    eprintln!("rights_cases: {failure}");
    let Some(refusal) = refusal(&failure) else {
        return ExitCode::FAILURE;
    };
    let exit = refusal.exit().value();
    say(vec![
        ("refused", number(refusal.code().value().into())),
        ("key", text(refusal.key())),
        ("class", text(refusal.class().key())),
        ("exit", number(exit.into())),
        ("owner", text(refusal.owner())),
        ("raised_by", text(refusal.raised_by())),
        ("fix", text(refusal.fix().key())),
        ("subcase", text(refusal.subcase().unwrap_or_default())),
        ("why", text(&failure)),
    ]);
    ExitCode::from(exit)
}
