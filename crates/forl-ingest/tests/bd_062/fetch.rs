//! The fetch run (§49.4 steps 1 to 6): what it asks, in which order, and where it stops. `World` stands for the network
//! here and answers from a list; the last test lets the real `Curl` ask a server of this process.

use super::*;
use forl_ingest::{
    Answer, Asked, Attempt, Curl, DurableVintageLedger, FetchJob, Fetching, KEY, KeyStore, Mirror,
    Outside, Request, Said, fetch,
};
use forl_runtime::{JobBudget, JobBudgetDecl, RetryPolicy, ScratchQuota};
use forl_src::WorkUnits;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::num::NonZeroU32;

const DATA: &str = "https://api.eia.gov/v2/petroleum/pnp/data?api_key={key}";
const PAGE: &str = "https://www.eia.gov/about/copyrights_reuse.php";
const COPY: &str = "https://zenodo.org/records/1/files/table.csv";
const SECRET: &str = "k3y/with+signs";
const CLASSIFIED: &[u8] = b"the terms page as it was classified";
const SECOND: u64 = 1_000_000_000;

/// What the network would say. Each address has its answers in order, and the last one again and again.
#[derive(Default)]
struct World {
    answers: BTreeMap<String, Vec<Result<Answer, String>>>,
    asked: Vec<String>,
    seconds: Vec<u64>,
    clock_ns: u64,
    /// How long each answer takes.
    slow_ns: u64,
}

fn says(status: u16, body: &[u8]) -> Result<Answer, String> {
    Ok(Answer {
        status,
        body: body.to_vec(),
    })
}

fn with_key() -> String {
    DATA.replace(KEY, "k3y%2Fwith%2Bsigns")
}

impl World {
    fn on(mut self, address: &str, answers: &[Result<Answer, String>]) -> Self {
        self.answers.insert(address.into(), answers.to_vec());
        self
    }

    /// The terms page is as it was, and the publisher has the table.
    fn usual() -> Self {
        Self::default()
            .on(PAGE, &[says(200, CLASSIFIED)])
            .on(&with_key(), &[says(200, TABLE)])
    }
}

impl Outside for World {
    fn get(&mut self, request: &Request<'_>) -> Result<Answer, String> {
        self.asked.push(request.address.into());
        self.seconds.push(request.max_seconds);
        self.clock_ns += self.slow_ns;
        let answers = self
            .answers
            .get_mut(request.address)
            .unwrap_or_else(|| panic!("nobody expected a request to {}", request.address));
        if answers.len() > 1 {
            answers.remove(0)
        } else {
            answers[0].clone()
        }
    }
    fn now(&mut self) -> UtcInstant {
        UtcInstant(utc("2026-11-20T00:00:00Z").0 + i64::try_from(self.clock_ns).unwrap())
    }
    fn elapsed_ns(&mut self) -> u64 {
        self.clock_ns
    }
    fn pause(&mut self, seconds: u32) {
        self.clock_ns += u64::from(seconds) * SECOND;
    }
}

fn budget(seconds: u64, attempts: u32) -> Option<JobBudget> {
    let declared = JobBudgetDecl {
        cores: 1,
        mem_bytes: 1 << 28,
        wall_ns: seconds * SECOND,
        work: WorkUnits(0),
        poll_quota: 0,
        priority: 0,
        retries: RetryPolicy::new(attempts).unwrap(),
        scratch: ScratchQuota::new(0, 0),
    };
    Some(JobBudget::new(declared).unwrap())
}

/// A folder with the key of SRC:EIA-01 in it.
fn keys(mode: u32) -> KeyStore {
    use std::os::unix::fs::PermissionsExt;
    let folder = scratch("keys");
    let file = folder.join("SRC+EIA-01");
    fs::write(&file, format!("{SECRET}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
    KeyStore::at(&folder)
}

fn mirror() -> Mirror {
    Mirror {
        id: "zenodo".into(),
        address: COPY.into(),
        rights: forl_src::RightsLabel {
            licences: BTreeSet::from([forl_src::LicenceObligation::Attribution(
                forl_src::NoticeId::parse("PUDL-CC-BY-4.0").unwrap(),
            )
            .id()]),
            ..forl_src::RightsLabel::default()
        },
    }
}

/// Everything that a run needs, so that each test names only what it changes.
struct Desk {
    catalogue: SourceCatalog,
    source: SourceId,
    grants: Vec<UseGrant>,
    who: TenantId,
    vintage: VintageId,
    classified: Digest32,
    stores: Admission,
    keys: KeyStore,
}

impl Desk {
    fn new() -> Self {
        let source = eia();
        Self {
            catalogue: catalogue(),
            grants: vec![public_domain(&source)],
            source,
            who: tenant("analysis-tenant"),
            vintage: vid("2025-01.r2025-04"),
            classified: b3(CLASSIFIED),
            stores: Admission::new(),
            keys: keys(0o600),
        }
    }

    fn run<'a>(
        &'a mut self,
        outside: &mut dyn Outside,
        change: impl FnOnce(&mut FetchJob<'a>),
    ) -> Fetching {
        let gate = Gatekeeper {
            catalogue: &self.catalogue,
            grants: &self.grants,
            revocations: &[],
        };
        let mut job = FetchJob {
            budget: budget(60, 10),
            catalogue: self.catalogue.content(),
            scope: scope(&self.who, &self.source, &self.vintage),
            address: DATA,
            terms_page: PAGE,
            classified_terms: Some(&self.classified),
            mirrors: &[],
            valid: (utc("2025-01-01T00:00:00Z"), utc("2025-02-01T00:00:00Z")),
            tries: NonZeroU32::new(3).unwrap(),
            max_bytes: 1 << 20,
        };
        change(&mut job);
        fetch(
            &job,
            &gate,
            &self.keys,
            outside,
            &mut Stores {
                analysis: &mut self.stores.analysis,
                quarantine: &mut self.stores.quarantine,
            },
        )
    }

    fn heads(&self) -> [forl_store::Anchor; 2] {
        [self.stores.analysis.head(), self.stores.quarantine.head()]
    }
}

fn who_was_asked(attempts: &[Attempt]) -> Vec<Asked> {
    attempts.iter().map(|one| one.asked.clone()).collect()
}

#[test]
fn a_fetch_reads_the_terms_first_and_writes_the_key_nowhere() {
    let (mut desk, mut world) = (Desk::new(), World::usual());
    let run = desk.run(&mut world, |_| {});
    assert_eq!(world.asked, [PAGE.to_owned(), with_key()]);
    assert_eq!(
        who_was_asked(&run.attempts),
        [Asked::Terms, Asked::Publisher]
    );
    let told = format!("{run:?}");
    assert!(!told.contains(SECRET) && !told.contains("k3y%2F"), "{told}");
    let fetched = run.outcome.unwrap();
    let spec = fetched.receipt.spec();
    assert_eq!(spec.route, DATA, "the receipt has the word for the key");
    assert_eq!(spec.key_ref.as_ref().unwrap().as_str(), "SRC:EIA-01");
    assert_eq!((spec.http_status, &spec.mirror), (200, &None));
    assert_eq!(spec.terms_snapshot, b3(CLASSIFIED));
    assert_eq!(fetched.receipt.bytes(), b3(TABLE));
    let stored = stored(fetched.admitted);
    assert_eq!(stored.label(), &eia_label());
    let table = stored.parse(&desk.stores.analysis, &schema()).unwrap();
    assert_eq!(table.records().len(), 2);
}

#[test]
fn a_job_without_a_budget_refuses_919_and_asks_nobody() {
    let (mut desk, mut world) = (Desk::new(), World::default());
    let error = desk
        .run(&mut world, |job| job.budget = None)
        .outcome
        .unwrap_err();
    assert_refusal(&error, 919, 2, None, "forl-runtime");
    assert!(world.asked.is_empty());
}

#[test]
fn a_job_that_names_no_terms_page_digest_asks_nobody() {
    let (mut desk, mut world) = (Desk::new(), World::default());
    let heads = desk.heads();
    let run = desk.run(&mut world, |job| job.classified_terms = None);
    let error = run.outcome.unwrap_err();
    assert!(matches!(error, IngestError::Misuse { .. }), "{error}");
    assert!(world.asked.is_empty());
    assert_eq!(desk.heads(), heads);
}

#[test]
fn a_job_for_another_catalogue_refuses_915_and_asks_nobody() {
    let (mut desk, mut world) = (Desk::new(), World::default());
    let heads = desk.heads();
    let error = desk
        .run(&mut world, |job| {
            job.catalogue = b3(b"another sources.toml")
        })
        .outcome
        .unwrap_err();
    assert_refusal(&error, 915, 6, None, "forl-src");
    assert!(world.asked.is_empty());
    assert_eq!(desk.heads(), heads);
}

#[test]
fn without_a_grant_or_a_row_nobody_is_asked() {
    let (mut desk, mut world) = (Desk::new(), World::default());
    desk.grants.clear();
    let error = desk.run(&mut world, |_| {}).outcome.unwrap_err();
    assert_refusal(&error, 508, 7, Some("use_grant_missing"), "forl-src");
    desk.source = src("SRC:ZZ-99");
    let error = desk.run(&mut world, |_| {}).outcome.unwrap_err();
    assert_refusal(&error, 508, 7, None, "forl-src");
    assert!(world.asked.is_empty());
}

#[test]
fn changed_terms_refuse_514_before_the_data_is_asked_for() {
    let mut desk = Desk::new();
    let heads = desk.heads();
    let mut world = World::default().on(PAGE, &[says(200, b"other terms")]);
    let run = desk.run(&mut world, |_| {});
    assert_refusal(&run.outcome.unwrap_err(), 514, 7, None, "forl-src");
    assert_eq!(world.asked, [PAGE]);
    assert_eq!(desk.heads(), heads);
    // A terms page that is not there is no terms page. Nothing is assumed of it.
    let mut world = World::default().on(PAGE, &[says(404, b"gone")]);
    let error = desk.run(&mut world, |_| {}).outcome.unwrap_err();
    assert_refusal(&error, 506, 5, None, "forl-ingest");
    assert_eq!(world.asked, [PAGE]);
}

#[test]
fn a_passing_fault_is_asked_again_and_each_attempt_is_written_down() {
    let mut desk = Desk::new();
    let mut world = World::usual().on(
        &with_key(),
        &[
            says(503, b"busy"),
            Err("curl ends with 28".into()),
            says(200, TABLE),
        ],
    );
    let run = desk.run(&mut world, |_| {});
    let said: Vec<_> = run.attempts.iter().map(|one| one.said.clone()).collect();
    assert!(matches!(
        said[1],
        Said::Answer {
            status: 503,
            bytes: 4,
            ..
        }
    ));
    assert_eq!(said[2], Said::Nothing("curl ends with 28".into()));
    assert_eq!(said.len(), 4);
    assert_eq!(world.clock_ns, 6 * SECOND, "it waited 2 and then 4 seconds");
    let receipt = run.outcome.unwrap().receipt;
    assert_eq!(receipt.fetched_utc(), run.attempts[3].at);
    // A 404 does not pass, so it is asked for once.
    let mut world = World::usual().on(&with_key(), &[says(404, b"gone")]);
    let run = desk.run(&mut world, |_| {});
    assert_eq!(run.attempts.len(), 2);
    let error = run.outcome.unwrap_err();
    assert_refusal(&error, 506, 5, None, "forl-ingest");
    assert!(error.to_string().contains("publisher: HTTP 404"), "{error}");
}

#[test]
fn the_budget_ends_a_fetch_by_time_and_by_attempts() {
    let busy = || World::usual().on(&with_key(), &[says(503, b"busy")]);
    let mut desk = Desk::new();
    let heads = desk.heads();
    let many = NonZeroU32::new(50).unwrap();
    let run = desk.run(&mut busy(), |job| {
        (job.budget, job.tries) = (budget(3600, 4), many);
    });
    assert_eq!(run.attempts.len(), 4);
    assert_refusal(&run.outcome.unwrap_err(), 903, 4, None, "forl-runtime");
    let mut world = busy();
    let run = desk.run(&mut world, |job| {
        (job.budget, job.tries) = (budget(20, 40), many);
    });
    let error = run.outcome.unwrap_err();
    assert!(
        matches!(error, IngestError::Budget(_)) && error.to_string().contains("Deadline"),
        "{error}"
    );
    assert_eq!(
        world.seconds,
        [20, 20, 18, 14, 6],
        "no request may outlast the budget"
    );
    // An answer that comes after the end is not kept.
    let mut late = World::usual();
    late.slow_ns = 25 * SECOND;
    let run = desk.run(&mut late, |job| job.budget = budget(40, 5));
    assert!(matches!(run.outcome, Err(IngestError::Budget(_))));
    assert_eq!(desk.heads(), heads);
}

#[test]
fn a_mirror_is_asked_only_when_the_publisher_gives_nothing_and_its_terms_join_the_label() {
    let mut desk = Desk::new();
    let mirrors = [mirror()];
    let mut world = World::usual();
    let run = desk.run(&mut world, |job| job.mirrors = &mirrors);
    assert_eq!(world.asked.len(), 2, "the publisher answered");
    assert_eq!(run.outcome.unwrap().receipt.spec().mirror, None);

    desk.vintage = vid("2025-01.r2025-04.mirror");
    let mut world = World::usual()
        .on(&with_key(), &[says(403, b"robots may not")])
        .on(COPY, &[says(200, TABLE)]);
    let run = desk.run(&mut world, |job| job.mirrors = &mirrors);
    assert_eq!(
        who_was_asked(&run.attempts),
        [
            Asked::Terms,
            Asked::Publisher,
            Asked::Mirror("zenodo".into())
        ]
    );
    let fetched = run.outcome.unwrap();
    let spec = fetched.receipt.spec();
    assert_eq!(
        (spec.route.as_str(), spec.mirror.as_deref()),
        (COPY, Some("zenodo"))
    );
    assert_eq!(spec.key_ref, None, "the mirror got no key");
    let stored = stored(fetched.admitted);
    let whole = forl_src::RightsLabel::union([&eia_label(), &mirrors[0].rights]);
    assert_eq!(stored.label(), &whole);
    assert_ne!(stored.label(), &eia_label());
}

#[test]
fn the_publisher_outranks_a_mirror_that_had_other_bytes_and_both_are_kept() {
    let mut desk = Desk::new();
    let mirrors = [mirror()];
    let other: &[u8] = b"REGISTRY_ID,NAME,CAPACITY_BPD,STATE\n110041234567,North,1,TX\n";
    let head = desk.stores.analysis.head();
    let mut ledger =
        DurableVintageLedger::rebuild(&mut desk.stores.analysis, head, &[PARSER]).unwrap();
    let blocked = World::usual()
        .on(&with_key(), &[says(403, b"no")])
        .on(COPY, &[says(200, other)]);
    let (copy, own) = (vid("2025-01.copy"), vid("2025-01.own"));
    // Nobody says that the one corrects the other. Both are January's file, and the mirror's came last.
    for (mut world, vintage) in [(World::usual(), &own), (blocked, &copy)] {
        desk.vintage = vintage.clone();
        let fetched = desk
            .run(&mut world, |job| job.mirrors = &mirrors)
            .outcome
            .unwrap();
        let row = IngestVintage::first_fetch(vintage.clone(), &fetched.receipt, "January", PARSER);
        let stored = stored(fetched.admitted);
        let head = desk.stores.analysis.head();
        ledger
            .append(
                &mut desk.stores.analysis,
                head,
                &stored,
                forl_ingest::CaptureProof {
                    vintage: &row,
                    receipt: &fetched.receipt,
                    release: None,
                },
                utc("2026-11-21T00:00:00Z"),
                &[PARSER],
            )
            .unwrap();
    }
    let later = utc("2026-12-01T00:00:00Z");
    let read = ledger
        .as_known_at(&desk.source, later, later, SelectionMode::RecordedBySystem)
        .unwrap();
    assert_eq!((read.vintage(), read.bytes()), (&own, b3(TABLE)));
    let kept: Vec<_> = ledger
        .captures()
        .map(|one| (one.vintage.bytes(), one.receipt.spec().mirror.clone()))
        .collect();
    assert_eq!(
        kept,
        [(b3(TABLE), None), (b3(other), Some("zenodo".to_owned()))]
    );
}

#[test]
fn a_key_that_is_missing_open_to_others_or_repeated_refuses_506() {
    let (mut desk, mut world) = (Desk::new(), World::usual());
    for (store, why) in [
        (KeyStore::none(), "no key store"),
        (KeyStore::at(&scratch("no-key")), "No such file"),
        (keys(0o644), "chmod 600"),
    ] {
        desk.keys = store;
        let error = desk.run(&mut world, |_| {}).outcome.unwrap_err();
        assert_refusal(&error, 506, 5, None, "forl-ingest");
        assert!(error.to_string().contains(why), "{error}");
    }
    assert!(world.asked.is_empty());
    // An answer that repeats the key would carry it into the store.
    desk.keys = keys(0o600);
    let heads = desk.heads();
    for spelled in [SECRET, "k3y%2Fwith%2Bsigns"] {
        let echo = format!("{{\"api_key\": \"{spelled}\"}}");
        let mut world = World::usual().on(&with_key(), &[says(200, echo.as_bytes())]);
        let error = desk.run(&mut world, |_| {}).outcome.unwrap_err();
        assert_refusal(&error, 506, 5, None, "forl-ingest");
        assert!(!format!("{error} {error:?}").contains(spelled), "{error}");
    }
    assert_eq!(desk.heads(), heads);
}

#[test]
fn only_an_address_of_the_row_is_asked() {
    let (mut desk, mut world) = (Desk::new(), World::default());
    for address in [
        "https://example.invalid/table.csv",
        "http://api.eia.gov/v2/data",
        "https://api.eia.gov.example.invalid/v2",
        "https://api.eia.gov@example.invalid/v2",
        "https://api.eia.gov/v2?a={key}&b={key}",
        "https://api.eia.gov/a\"b",
        "https://api.eia.gov/a b",
        "file:///etc/hosts",
        "api.eia.gov/v2",
    ] {
        let error = desk
            .run(&mut world, |job| job.address = address)
            .outcome
            .unwrap_err();
        assert!(
            matches!(error, IngestError::Misuse { .. }),
            "{address}: {error}"
        );
    }
    for (id, address) in [
        ("plain", "http://example.invalid/table.csv"),
        ("key", "https://example.invalid/table.csv?k={key}"),
    ] {
        let mirrors = [Mirror {
            id: id.into(),
            address: address.into(),
            ..mirror()
        }];
        let run = desk.run(&mut world, |job| job.mirrors = &mirrors);
        assert!(
            matches!(run.outcome, Err(IngestError::Misuse { .. })),
            "{address}"
        );
    }
    assert!(world.asked.is_empty());
}

#[test]
fn a_tu_source_ends_in_quarantine_and_nothing_is_parsed() {
    let mut desk = Desk::new();
    desk.source = src("SRC:ST-01");
    desk.who = tenant("quarantine-rights-review");
    desk.grants = vec![
        UseGrant::quarantine_capture(
            gid("st-01-quarantine"),
            desk.who.clone(),
            desk.source.clone(),
            utc(T0),
        )
        .unwrap(),
    ];
    let [analysis, quarantine] = desk.heads();
    let address = "https://www.energy.ca.gov/media/6522";
    let page = "https://www.energy.ca.gov/conditions-of-use";
    let mut world = World::default()
        .on(page, &[says(200, CLASSIFIED)])
        .on(address, &[says(200, TABLE)]);
    let run = desk.run(&mut world, |job| {
        (job.address, job.terms_page) = (address, page);
    });
    let fetched = run.outcome.unwrap();
    let Admitted::Quarantined(held) = fetched.admitted else {
        panic!("a tu source was stored for analysis");
    };
    assert_eq!(held.receipt, fetched.receipt.digest());
    assert_eq!(
        desk.stores.quarantine.blobs().read(held.blob).unwrap(),
        TABLE
    );
    assert_eq!(desk.stores.analysis.head(), analysis);
    assert_ne!(desk.stores.quarantine.head(), quarantine);
}

/// Answers `count` requests on this machine, one after another, and returns what each asked for.
fn server(count: usize) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let here = format!("http://{}", door.local_addr().unwrap());
    let asked = std::thread::spawn(move || {
        let mut asked = Vec::new();
        for _ in 0..count {
            let (mut guest, _) = door.accept().unwrap();
            let (mut head, mut part) = (Vec::new(), [0; 1024]);
            while !head.windows(4).any(|end| end == b"\r\n\r\n") {
                let read = guest.read(&mut part).unwrap();
                assert_ne!(read, 0, "the guest left");
                head.extend_from_slice(&part[..read]);
            }
            let head = String::from_utf8(head).unwrap();
            let path = head.split(' ').nth(1).unwrap().to_owned();
            let (status, more, body): (_, &str, &[u8]) = match path.as_str() {
                "/terms" => ("200 OK", "", CLASSIFIED),
                "/table?api_key=k3y%2Fwith%2Bsigns" => ("200 OK", "", TABLE),
                "/moved" => ("302 Found", "Location: /terms\r\n", b""),
                "/long" => ("200 OK", "", &[b'x'; 5000]),
                _ => ("404 Not Found", "", b"no"),
            };
            // A guest that has read enough may close first.
            let _ = write!(
                guest,
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\n{more}Connection: close\r\n\r\n",
                body.len()
            )
            .and_then(|()| guest.write_all(body));
            asked.push(head);
        }
        asked
    });
    (here, asked)
}

#[test]
fn curl_asks_a_real_server_and_follows_nothing() {
    let (here, asked) = server(6);
    let mut curl = Curl::new();
    let mut get = |path: &str, max_bytes: u64| {
        curl.get(&Request {
            address: &format!("{here}{path}"),
            max_bytes,
            max_seconds: 20,
        })
    };
    assert_eq!(get("/terms", 1000), says(200, CLASSIFIED));
    assert_eq!(get("/moved", 1000), says(302, b""));
    assert_eq!(get("/none", 1000), says(404, b"no"));
    assert_eq!(get("/long", 1000), Err("more than 1000 bytes".into()));
    // A whole job through it. The row of SRC:EIA-01 names this server instead of EIA's.
    let registries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registries");
    let copy = scratch("registries");
    for name in ["sources.toml", "milestones.toml"] {
        let text = fs::read_to_string(registries.join(name)).unwrap();
        fs::write(copy.join(name), text.replace("https://api.eia.gov", &here)).unwrap();
    }
    let mut desk = Desk::new();
    desk.catalogue = SourceCatalog::load(&copy, installed_phase(&registries).unwrap()).unwrap();
    let (address, page) = (
        format!("{here}/table?api_key={KEY}"),
        format!("{here}/terms"),
    );
    let run = desk.run(&mut curl, |job| {
        (job.address, job.terms_page) = (&address, &page);
    });
    assert_eq!(run.outcome.unwrap().receipt.bytes(), b3(TABLE));
    let asked = asked.join().unwrap();
    assert!(asked[5].starts_with("GET /table?api_key=k3y%2Fwith%2Bsigns "));
    assert!(asked[5].contains("User-Agent: forl-ingest\r\n"));
    // Nobody listens there any more.
    let gone = curl.get(&Request {
        address: &page,
        max_bytes: 10,
        max_seconds: 20,
    });
    assert_eq!(gone, Err("curl ends with 7".into()));
}
