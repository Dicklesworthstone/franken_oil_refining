//! The forecast ledger (§10.2; BD-049): the registrations of week 0, read into forl-claim's typed record.
//!
//! The time stamps cover a registration's bytes, so those stay as they are and keep their id. What is typed is read from
//! them, by one strict reader: it knows each field and refuses any other. A changed target, distribution or cutoff
//! therefore has other bytes, another id and no time stamp. [`ForecastLedger`] keeps them in a journal.

mod journal;

pub use journal::{ForecastLedger, KeptForecast, Standing};

use crate::rfc3161::{TIME_STAMP_VERIFIER, check_time_stamp, instant};
use crate::{IngestError, ParserId};
use forl_claim::{
    ActionCondition, Author, BaselineId, ClaimError, Commitment, Completion, Decimal,
    ForecastRegistrationId, Form, NotVerified, Observable, OutcomeSupport, PredictiveDist,
    QuestionRef, ResolutionRule, ScoringContract, ScoringRule, TimeReceipt, VintageRule,
    Visibility, Weights,
};
use forl_src::{Digest32, JsonValue, SimDurationNs, SourceId, TimeAxis, UtcInstant};
use std::collections::{BTreeMap, BTreeSet};

/// The reader of week 0's registrations. It is part of what a typed record rests on.
pub const WK0_FORECAST: ParserId = ParserId {
    name: "forl.forecast.v1",
    version: "1",
};

/// The hash domain of week 0's ids: BLAKE3 of this and the body, one after the other (`forecasts/wk0/format.json`).
const WK0_DOMAIN: &[u8] = b"forl.forecast.commitment.v1";

const LINEAR: &str = "piecewise linear between adjacent registered quantiles";
const MASS_AT_ENDS: &str = "no extrapolation: probability 0.05 at or below q05 and 0.05 at or above q95, as point masses at q05 and q95";
const CRPS: &str = "CRPS of the registered quantile completion (tails and interpolation as above)";

type Read<T> = Result<T, IngestError>;

fn unsupported(detail: impl Into<String>) -> IngestError {
    IngestError::SchemaUnsupported {
        parser: WK0_FORECAST,
        detail: detail.into(),
    }
}

fn malformed(detail: &'static str) -> IngestError {
    IngestError::Claim(ClaimError::PredictiveMalformed { detail })
}

/// A JSON object with its place in the document.
#[derive(Clone, Copy)]
struct Object<'a> {
    at: &'a str,
    value: &'a JsonValue,
}

impl<'a> Object<'a> {
    fn open(value: &'a JsonValue, at: &'a str) -> Read<Self> {
        match value {
            JsonValue::Object(_) => Ok(Self { at, value }),
            _ => Err(unsupported(format!("`{at}` is not an object"))),
        }
    }

    /// It has all of `need` and nothing beside that but `may`.
    fn closed(self, need: &[&str], may: &[&str]) -> Read<Self> {
        let JsonValue::Object(members) = self.value else {
            return Err(unsupported(format!("`{}` is not an object", self.at)));
        };
        let known = |name: &str| need.contains(&name) || may.contains(&name);
        if let Some((name, _)) = members.iter().find(|(name, _)| !known(name)) {
            return Err(unsupported(format!("unknown field `{}.{name}`", self.at)));
        }
        need.iter()
            .try_for_each(|name| self.get(name).map(|_| ()))?;
        Ok(self)
    }

    fn get(self, name: &str) -> Read<&'a JsonValue> {
        let missing = || unsupported(format!("`{}.{name}` is missing", self.at));
        self.value.get(name).ok_or_else(missing)
    }

    fn inner(self, name: &'a str) -> Read<Self> {
        Self::open(self.get(name)?, name)
    }

    fn text(self, name: &str) -> Read<&'a str> {
        let wrong = || unsupported(format!("`{}.{name}` is not a text", self.at));
        self.get(name)?.as_str().ok_or_else(wrong)
    }

    fn owned(self, name: &str) -> Read<String> {
        self.text(name).map(str::to_owned)
    }

    /// The field holds this text. Another one asks for a reader that knows it.
    fn is(self, name: &str, known: &str) -> Read<()> {
        let found = self.text(name)?;
        if found == known {
            return Ok(());
        }
        Err(unsupported(format!(
            "`{}.{name}` is {found:?}, and only {known:?} is known",
            self.at
        )))
    }

    fn time(self, name: &str) -> Read<UtcInstant> {
        let text = self.text(name)?;
        instant(text).ok_or_else(|| unsupported(format!("`{}.{name}` is no UTC time", self.at)))
    }

    fn digest(self, name: &str) -> Read<Digest32> {
        let hex = self.text(name)?;
        hex.strip_prefix("blake3:")
            .unwrap_or(hex)
            .parse()
            .map_err(|_| unsupported(format!("`{}.{name}` is no digest", self.at)))
    }

    fn list(self, name: &str) -> Read<&'a [JsonValue]> {
        match self.get(name)? {
            JsonValue::Array(items) => Ok(items),
            _ => Err(unsupported(format!("`{}.{name}` is not a list", self.at))),
        }
    }

    /// Numbers are written as texts, because a reader may round a JSON number.
    fn decimals(self, name: &str) -> Read<Vec<Decimal>> {
        let number = |item: &JsonValue| item.as_str().and_then(Decimal::parse);
        let read = self.list(name)?.iter().map(number).collect::<Option<_>>();
        read.ok_or_else(|| malformed("a number that is no decimal in quotes"))
    }
}

fn parse(bytes: &[u8]) -> Read<JsonValue> {
    let text = std::str::from_utf8(bytes).map_err(|_| unsupported("the bytes are not UTF-8"))?;
    JsonValue::parse(text).map_err(|error| unsupported(error.to_string()))
}

fn baseline(name: &str) -> BaselineId {
    match name {
        "Persistence" => BaselineId::Persistence,
        "SeasonalNaive" => BaselineId::SeasonalNaive,
        "Climatology" => BaselineId::Climatology,
        other => BaselineId::Named(other.to_owned()),
    }
}

/// `[0, inf)`, `[0, 100]` or `(-inf, inf)`.
fn support(text: &str, atoms: Vec<Decimal>) -> Option<OutcomeSupport> {
    let (left, right) = text.split_once(", ")?;
    let least = match left {
        "(-inf" => None,
        _ => Some(Decimal::parse(left.strip_prefix('[')?)?),
    };
    let most = match right {
        "inf)" => None,
        _ => Some(Decimal::parse(right.strip_suffix(']')?)?),
    };
    Some(OutcomeSupport {
        least,
        most,
        atoms: BTreeSet::from_iter(atoms),
    })
}

fn contract(body: Object<'_>) -> Read<ScoringContract> {
    let missing = |field| IngestError::Claim(ClaimError::ScoringContractMissing { field });
    if body.value.get("contract").is_none() {
        return Err(missing("contract"));
    }
    let contract = body.inner("contract")?;
    let fields = [
        "representation",
        "grid",
        "ordering",
        "weights",
        "tails",
        "interpolation",
        "support",
        "atoms",
        "score_name",
        "score_version",
    ];
    if let Some(field) = fields.into_iter().find(|f| contract.value.get(f).is_none()) {
        return Err(missing(field));
    }
    contract.closed(&fields, &[])?;
    contract.is("representation", "quantiles")?;
    contract.is("ordering", "ascending; non-crossing")?;
    contract.is("weights", "uniform")?;
    contract.is("interpolation", LINEAR)?;
    contract.is("tails", MASS_AT_ENDS)?;
    contract.is("score_name", CRPS)?;
    body.inner("rule")?
        .closed(&["name"], &[])?
        .is("name", "CRPS")?;
    let atoms = contract.decimals("atoms")?;
    Ok(ScoringContract {
        version: contract.owned("score_version")?,
        form: Form::Grid {
            levels: contract.decimals("grid")?,
            weights: Weights::Uniform,
            completion: Some(Completion::LinearWithMassAtEnds),
        },
        support: support(contract.text("support")?, atoms)
            .ok_or_else(|| unsupported("`contract.support` is no interval"))?,
        rule: ScoringRule::Crps,
    })
}

fn forecast(body: Object<'_>, contract: &ScoringContract) -> Read<PredictiveDist> {
    let dist = body.inner("dist")?;
    match dist.text("kind")? {
        "abstain" => {
            dist.closed(&["kind"], &[])?;
            Ok(PredictiveDist::Abstain)
        }
        "quantiles" => {
            dist.closed(&["kind", "levels", "values"], &[])?;
            // The body says its levels twice. They have to agree.
            let levels = dist.decimals("levels")?;
            if !matches!(&contract.form, Form::Grid { levels: grid, .. } if *grid == levels) {
                return Err(malformed("the levels are not those of the contract"));
            }
            Ok(PredictiveDist::Quantiles(dist.decimals("values")?))
        }
        _ => Err(malformed("not the form that the contract asks for")),
    }
}

fn resolution(body: Object<'_>) -> Read<ResolutionRule<UtcInstant>> {
    let fields = ["source_id", "release", "release_date", "vintage_rule"];
    let resolution = body.inner("resolution")?.closed(&fields, &[])?;
    let rule = resolution.inner("vintage_rule")?;
    let vintage = match rule.text("kind")? {
        "FirstRelease" => {
            rule.closed(&["kind"], &[])?;
            VintageRule::FirstRelease
        }
        "VintageAt" => VintageRule::VintageAt(rule.closed(&["kind", "at"], &[])?.time("at")?),
        "Final" => {
            rule.closed(&["kind"], &[])?;
            VintageRule::Final
        }
        other => return Err(unsupported(format!("unknown vintage rule {other:?}"))),
    };
    let source = resolution.text("source_id")?;
    Ok(ResolutionRule::Release {
        source: SourceId::parse(source)
            .map_err(|_| unsupported(format!("{source:?} is no source id")))?,
        release: resolution.owned("release")?,
        vintage,
    })
}

/// A registration of week 0: what its bytes say, under the id that its time stamps cover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wk0Forecast {
    pub id: ForecastRegistrationId,
    pub commitment: Commitment<UtcInstant>,
    /// When its outcome was first to be had, if the ledger knew that then.
    pub first_available: Option<UtcInstant>,
}

impl Wk0Forecast {
    /// # Errors
    ///
    /// 902 for a field that this reader does not know or misses, 213 without a scoring contract or for numbers that are none.
    pub fn read(bytes: &[u8]) -> Result<Self, IngestError> {
        let value = parse(bytes)?;
        let body = Object::open(&value, "body")?;
        body.is("schema", WK0_FORECAST.name)?;
        let contract = contract(body)?;
        body.closed(
            &[
                "schema",
                "axis",
                "target_series",
                "resolution",
                "quantity",
                "dist",
                "author",
                "recorded",
                "rule",
                "contract",
                "baseline",
                "release_due",
                "visibility",
                "segment",
                "condition",
                "chain_prev",
                "calibration",
                "imprint_alg",
            ],
            &["first_availability", "replaces"],
        )?;
        body.is("axis", "Utc")?;
        body.is("calibration", "uncalibrated")?;
        body.is("imprint_alg", "sha256")?;
        body.inner("condition")?
            .closed(&["kind"], &[])?
            .is("kind", "Unconditional")?;

        let target = body.inner("target_series")?.closed(
            &[
                "observable",
                "series",
                "propkey",
                "support",
                "family",
                "instance",
            ],
            &[],
        )?;
        let quantity = body.inner("quantity")?.closed(
            &["quantity", "unit", "aggregation", "region", "horizon"],
            &[],
        )?;
        let horizon = quantity.inner("horizon")?.closed(&["start", "end"], &[])?;
        // Beside the question the segment says how the model was run. That stays in the bytes.
        let segment = body.inner("segment")?;
        let author = body.inner("author")?.closed(&["kind", "id"], &[])?;
        let name = author.owned("id")?;
        let against = body
            .inner("baseline")?
            .closed(&["kind"], &["primary", "registrations", "role"])?;
        let mut beside = BTreeMap::new();
        if let Some(value) = against.value.get("registrations") {
            let registered = Object::open(value, "registrations")?;
            if let JsonValue::Object(members) = value {
                for (kind, _) in members {
                    let id = ForecastRegistrationId(registered.digest(kind)?);
                    beside.insert(baseline(kind), id);
                }
            }
        }
        // A baseline says that it is one. Every other forecast names the baselines beside which it stands.
        let companion = against.value.get("role").is_some();
        if companion {
            against.is("role", "companion")?;
        }
        if companion != beside.is_empty() {
            return Err(unsupported(
                "either it is a baseline or it names its baselines",
            ));
        }
        let optional = |name: &str| body.value.get(name).is_some();

        let commitment = Commitment {
            axis: TimeAxis::Utc,
            question: QuestionRef::Public {
                family: segment.owned("family")?,
                instance: segment.owned("question")?,
                frozen: segment.digest("questions")?,
            },
            observable: Observable {
                series: target.owned("series")?,
                prop_key: target.owned("propkey")?,
                support: target.owned("support")?,
                unit: quantity.owned("unit")?,
            },
            horizon: (horizon.time("start")?, horizon.time("end")?),
            dist: forecast(body, &contract)?,
            contract,
            condition: ActionCondition::Exogenous,
            resolution: resolution(body)?,
            baseline: baseline(against.text("kind")?),
            beside,
            author: match author.text("kind")? {
                "ModelVersion" => Author::ModelVersion(name),
                "Agent" => Author::Agent(name),
                "Entrant" => Author::Entrant(name),
                other => return Err(unsupported(format!("unknown author {other:?}"))),
            },
            visibility: match body.text("visibility")? {
                "Public" => Visibility::Public,
                "Internal" => Visibility::Internal,
                other => return Err(unsupported(format!("unknown visibility {other:?}"))),
            },
            recorded: body.time("recorded")?,
            release_due: body.time("release_due")?,
            replaces: if optional("replaces") {
                Some(ForecastRegistrationId(body.digest("replaces")?))
            } else {
                None
            },
            chain_prev: body.digest("chain_prev")?,
        };
        let first_available = if optional("first_availability") {
            Some(body.time("first_availability")?)
        } else {
            None
        };
        Ok(Self {
            id: id_of(bytes),
            commitment,
            first_available,
        })
    }
}

fn id_of(body: &[u8]) -> ForecastRegistrationId {
    ForecastRegistrationId(Digest32::of_content(&[WK0_DOMAIN, body].concat()))
}

/// The files of one registration, as they lie in `forecasts/wk0`.
#[derive(Clone, Copy, Debug)]
pub struct Wk0Files<'a> {
    pub body: &'a [u8],
    pub envelope: &'a [u8],
    /// The name of each authority and its token, in the order of the names.
    pub tokens: &'a [(&'a str, &'a [u8])],
    /// The digest of the ledger's format, which [`ForecastLedger::keep_document`] has kept.
    pub format: Digest32,
}

/// The cutoff that the frozen question set gives the question of this commitment. The set is the one whose digest the
/// commitment carries, and what it asks is what the commitment answers: the same series, unit and time.
///
/// # Errors
///
/// 902 for another set, for a question that is not in it or stands there twice, and for an answer to another one.
pub fn frozen_cutoff(
    questions: &[u8],
    commitment: &Commitment<UtcInstant>,
) -> Result<UtcInstant, IngestError> {
    let QuestionRef::Public {
        instance, frozen, ..
    } = &commitment.question
    else {
        return Err(unsupported("a slot has no question set"));
    };
    if Digest32::of_content(questions) != *frozen {
        return Err(unsupported("not the question set that the forecast names"));
    }
    let value = parse(questions)?;
    let set = Object::open(&value, "question set")?;
    let mut cutoff = None;
    for item in set.list("questions")? {
        let question = Object::open(item, "question")?;
        if question.text("qid")? == instance {
            if cutoff.is_some() {
                return Err(unsupported(format!("the set asks {instance} twice")));
            }
            let asked = question.inner("horizon")?;
            let Observable {
                series,
                prop_key,
                support,
                unit,
            } = &commitment.observable;
            let same = commitment.horizon == (asked.time("start")?, asked.time("end")?)
                && question.text("series")? == series
                && question.text("propkey")? == prop_key
                && question.text("support")? == support
                && question.text("unit")? == unit;
            if !same {
                return Err(unsupported(format!("this does not answer {instance}")));
            }
            cutoff = Some(question.time("release_due")?);
        }
    }
    cutoff.ok_or_else(|| unsupported(format!("the set does not ask {instance}")))
}

/// What there is to say for a registration: its envelope, held to its tokens and to the format that describes the time-stamping
/// authorities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wk0Admission {
    /// A token counts only if both verifiers of the envelope accept it, and [`check_time_stamp`] too, here and now.
    pub receipts: Vec<TimeReceipt>,
    /// The registration lies in a public commit.
    pub published: bool,
}

impl Wk0Admission {
    /// # Errors
    ///
    /// 902 for the envelope of another registration, for other tokens than those that were verified, for one that is dated otherwise
    /// than it says itself, for an authority that the format does not know, and for missing fields.
    pub fn read(format: &[u8], files: Wk0Files<'_>) -> Result<Self, IngestError> {
        if Digest32::of_content(format) != files.format {
            return Err(unsupported("not the format that the registration names"));
        }
        let (format, envelope) = (parse(format)?, parse(files.envelope)?);
        let format = Object::open(&format, "format")?;
        let envelope = Object::open(&envelope, "envelope")?;
        if ForecastRegistrationId(envelope.digest("commitment_id")?) != id_of(files.body) {
            return Err(unsupported("the envelope is of another registration"));
        }
        let by_whom = [
            envelope.text("verifier")?,
            envelope.text("oracle_version")?,
            TIME_STAMP_VERIFIER,
        ]
        .join(" and ");
        let authorities = format.list("tsas")?;
        let read = |item| receipt(Object::open(item, "receipt")?, authorities, files, &by_whom);
        let receipts = envelope.list("receipts")?.iter().map(read);
        let receipts = receipts.collect::<Read<Vec<_>>>()?;
        let mut names: Vec<_> = receipts.iter().map(|r| r.authority.as_str()).collect();
        names.sort_unstable();
        if !names
            .into_iter()
            .eq(files.tokens.iter().map(|(name, _)| *name))
        {
            return Err(other_tokens());
        }
        Ok(Self {
            receipts,
            published: *envelope.get("commit_hash")? != JsonValue::Null,
        })
    }
}

fn other_tokens() -> IngestError {
    unsupported("these are not the tokens that were verified")
}

fn receipt(
    receipt: Object<'_>,
    authorities: &[JsonValue],
    files: Wk0Files<'_>,
    by_whom: &str,
) -> Result<TimeReceipt, IngestError> {
    let name = receipt.text("tsa")?;
    let is_it = |a: &&JsonValue| a.get("id").and_then(JsonValue::as_str) == Some(name);
    let known = authorities.iter().find(is_it);
    let known = known.ok_or_else(|| unsupported(format!("unknown authority {name:?}")))?;
    let authority = Object::open(known, "authority")?;
    let token = receipt.digest("token_blake3")?;
    let is_it = |(n, bytes): &&(&str, &[u8])| *n == name && Digest32::of_content(bytes) == token;
    let (_, bytes) = files.tokens.iter().find(is_it).ok_or_else(other_tokens)?;

    let yes = |field| Ok::<_, IngestError>(*receipt.get(field)? == JsonValue::Bool(true));
    let in_seconds = |of: Object<'_>, field| {
        let accuracy = seconds(of.text(field)?);
        accuracy.ok_or_else(|| unsupported(format!("`{field}` is no time in seconds")))
    };
    let (issued, accuracy) = (
        receipt.time("gen_time")?,
        in_seconds(receipt, "accuracy_used_s")?,
    );
    // The archived root decides, not the one that the envelope names.
    let root = authority.digest("anchor_spki_sha256")?;
    let ours = check_time_stamp(bytes, files.body, root);
    if let Ok(stamp) = &ours {
        let fallback = in_seconds(authority, "accuracy_fallback_s")?;
        if (issued, accuracy) != (stamp.issued, stamp.accuracy.unwrap_or(fallback)) {
            return Err(unsupported("the envelope dates a token otherwise"));
        }
    }
    let verified = if receipt.digest("anchor_spki_sha256")? != root {
        Err(NotVerified::CertificateUnknown)
    } else if yes("verifier")? != yes("oracle")? {
        Err(NotVerified::PortReferenceDisagree)
    } else {
        match (yes("verified")? && yes("verifier")?, ours) {
            (true, Ok(_)) => Ok(by_whom.to_owned()),
            (false, Err(no)) => Err(no.why),
            _ => Err(NotVerified::PortReferenceDisagree),
        }
    };
    Ok(TimeReceipt {
        authority: name.to_owned(),
        operator: authority.owned("operator")?,
        root,
        token,
        issued,
        accuracy,
        verified,
    })
}

/// `60` or `0.5`, in nanoseconds.
fn seconds(text: &str) -> Option<SimDurationNs> {
    let (whole, part) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |s: &str| matches!(s.len(), 1..=9) && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !digits(part) {
        return None;
    }
    format!("{whole}{part:0<9}").parse().ok().map(SimDurationNs)
}
