//! A program from outside plays a set of months that is fixed before it begins (RC-38, a first part of NS-04).
//!
//! The rules give the design. The design and a secret give the months. FORL's own managers play them, and what they earned is committed to. All of
//! that is in the name of the battery, which is printed before the program plays its first month. It plays one month after the other, as a new process
//! each time. A month in which it dies counts like the others, because the refinery runs on without it. The end tells the secret, and how much more or
//! less than a rival the program earned: than the one that was declared, and than each of the others.

use super::ahead::{Ceiling, suited};
use super::hours::{OPENS_AT, Setting, Works};
use super::luck::Luck;
use super::managers::{MENU, Manager, Played, play_as};
use super::outside::{self, Player, next_line, play_with, quoted, sealed_help};
use super::plant::{DAY_NS, Outside, STOCKS};
use super::result;
use super::truth::Hidden;
use forl_gym_contract::{
    AttributionDecl, BaselineResultsCommitment, BatteryManifest, BlockKey, CastCache, CastRef,
    Commitments, CoordinationProtocol, DecisionServiceModel, EmulatorPin, HorizonLaw,
    MANIFEST_GRAMMAR, MarkPolicyRef, PriceListRef, ScenarioRef, SeedBlockCommitment, SeedBlockId,
    StudyDeclRef,
};
use forl_types::{Digest32, Encoder, SimDurationNs};
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;
use std::io::{BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};
use std::time::{Duration, Instant};

/// What a program may take for a month, for each of its days.
pub const MINUTES_A_DAY: u64 = 10;

/// What is fixed before anybody plays.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub sealed: bool,
    pub months: usize,
    pub days: usize,
    pub secret: u64,
    /// What the program may take for a month.
    pub patience: Duration,
}

impl Set {
    /// Whom the program has to beat. Named before it plays, because out of six the best one could be picked afterwards.
    pub fn rival(&self) -> Manager {
        if self.sealed {
            Manager::Learns
        } else {
            Manager::Plans
        }
    }

    pub fn managers(&self) -> [Manager; 6] {
        if self.sealed {
            Manager::SEALED
        } else {
            Manager::ALL
        }
    }

    /// All that is said beforehand but the months.
    fn design(&self, book: &Works) -> BatteryManifest {
        let digest = |domain: &'static str, fields: &[&[u8]]| {
            let mut out = Encoder::new();
            for field in fields {
                out.field(field);
            }
            Digest32::of(domain, &out.into_bytes())
        };
        let usual: Vec<_> = STOCKS
            .iter()
            .map(|stock| stock.dollars.to_le_bytes())
            .collect();
        let usual: Vec<&[u8]> = usual.iter().map(|dollars| dollars.as_slice()).collect();
        let opens = Setting::USUAL.heated(if self.sealed { OPENS_AT } else { 0 });
        let hours = MENU.iter().chain([&opens]).map(|setting| {
            let hour = book.at(*setting).expect("a setting of the menu");
            hour.digest()
        });
        let hours: Vec<_> = hours.collect();
        let knows = book.knows().expect("hours from a text go back into one");
        let hours = hours.iter().map(|hour| hour.as_bytes().as_slice());
        let hours: Vec<&[u8]> = hours.chain([knows.as_bytes()]).collect();
        let words = [
            outside::help(),
            help(),
            if self.sealed {
                sealed_help()
            } else {
                String::new()
            },
        ];
        let study = format!(
            "earned_usd less that of {:?}, mean of {} months, 95% interval by Student's t",
            self.rival().name(),
            self.months
        );
        let casts = self.managers().map(|manager| {
            digest(
                "forl.refinery-month.manager.v1",
                &[manager.name().as_bytes()],
            )
        });
        BatteryManifest {
            grammar: MANIFEST_GRAMMAR,
            prices: PriceListRef(digest("forl.refinery-month.prices.v1", &usual)),
            mark_policy: MarkPolicyRef(digest(
                "forl.refinery-month.marks.v1",
                &[b"what the tanks hold beyond the first morning's, at the last morning's prices"],
            )),
            casts: casts.map(CastRef).to_vec(),
            emulator_pin: EmulatorPin(digest("forl.refinery-month.refinery.v1", &hours)),
            scenario: ScenarioRef(digest(
                "forl.refinery-month.rules.v1",
                &[
                    words[0].as_bytes(),
                    words[1].as_bytes(),
                    words[2].as_bytes(),
                    &self.patience.as_millis().to_le_bytes(),
                ],
            )),
            study: StudyDeclRef(digest("forl.refinery-month.study.v1", &[study.as_bytes()])),
            // One manager, whose moves are the words of the rules.
            seats: Vec::new(),
            fixed_slots: Vec::new(),
            decision_service: Some(DecisionServiceModel::m1_zero_latency()),
            horizon: Some(HorizonLaw::Fixed {
                h: SimDurationNs(self.days as i64 * DAY_NS),
            }),
            attribution: AttributionDecl {
                columns: Vec::new(),
            },
            coordination: CoordinationProtocol::default(),
            commitments: Commitments {
                seed_blocks: Vec::new(),
                truth: digest("forl.refinery-month.nothing.v1", &[]),
                baseline_results: digest("forl.refinery-month.nothing.v1", &[]),
            },
        }
    }

    /// The numbers of the months. Without the secret nobody can work them out.
    fn seeds(&self, key: &BlockKey) -> Vec<u64> {
        let each = (0..self.months as u64).map(|month| {
            let mut out = Encoder::new();
            out.field(key.0.as_bytes());
            out.field(&self.secret.to_le_bytes());
            out.field(&month.to_le_bytes());
            let drawn = Digest32::of("forl.refinery-month.entered.v1", &out.into_bytes());
            u64::from_le_bytes(drawn.as_bytes()[..8].try_into().expect("eight bytes"))
        });
        each.collect()
    }
}

/// A month of the set.
struct Month<'a> {
    works: &'a Works,
    menu: &'a [Setting],
    outside: Outside,
    hidden: Option<Hidden>,
}

/// `of` each number below `count`, on as many threads as the machine has, in order. Where it has one, nothing is started.
pub fn at_once<T: Send>(
    count: usize,
    of: impl Fn(usize) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    let threads = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(count);
    let next = AtomicUsize::new(0);
    let works = || {
        let mut done = Vec::new();
        loop {
            let k = next.fetch_add(1, Ordering::Relaxed);
            if k >= count {
                return done;
            }
            done.push((k, of(k)));
        }
    };
    let at_the_same_time = || {
        std::thread::scope(|scope| {
            let threads: Vec<_> = (0..threads).map(|_| scope.spawn(works)).collect();
            let ended = threads
                .into_iter()
                .map(|thread| thread.join().expect("a month that ends"));
            ended.flatten().collect::<Vec<_>>()
        })
    };
    // A browser gives a program no threads.
    let mut all = if threads > 1 {
        at_the_same_time()
    } else {
        works()
    };
    all.sort_by_key(|(k, _)| *k);
    all.into_iter().map(|(_, one)| one).collect()
}

/// `Student's t` that a draw stays below with this chance, for a chance above one half.
pub fn student(freedom: u32, chance: f64) -> f64 {
    // With t = sqrt(freedom) tan(a) the density is a power of cos(a).
    const STEPS: usize = 20_000;
    let width = FRAC_PI_2 / STEPS as f64;
    let part = |k: usize| ((k as f64 + 0.5) * width).cos().powi(freedom as i32 - 1);
    let all: f64 = (0..STEPS).map(part).sum();
    let mut left = (2.0 * chance - 1.0) * all;
    for k in 0..STEPS {
        if left <= part(k) {
            let angle = (k as f64 + left / part(k)) * width;
            return f64::from(freedom).sqrt() * angle.tan();
        }
        left -= part(k);
    }
    f64::INFINITY
}

/// What the program earned beside somebody else in the same months, dollars a month.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beside {
    pub more: f64,
    /// Half of the 95% interval.
    pub give_or_take: f64,
    /// The least true difference that so many months show in four of five tries.
    pub could_tell: f64,
}

impl Beside {
    /// Nothing without two months, because one month does not say how much they differ.
    pub fn of(differences: &[f64]) -> Option<Self> {
        let freedom = u32::try_from(differences.len()).ok()?.checked_sub(1)?;
        if freedom == 0 {
            return None;
        }
        let months = differences.len() as f64;
        let more = differences.iter().sum::<f64>() / months;
        let spread = differences
            .iter()
            .map(|one| (one - more).powi(2))
            .sum::<f64>();
        let error = (spread / f64::from(freedom) / months).sqrt();
        let sure = student(freedom, 0.975);
        Some(Self {
            more,
            give_or_take: sure * error,
            could_tell: (sure + student(freedom, 0.8)) * error,
        })
    }

    pub fn says(&self) -> &'static str {
        if self.more > self.give_or_take {
            "more"
        } else if self.more < -self.give_or_take {
            "less"
        } else {
            "cannot tell"
        }
    }
}

/// The program at the other end of two pipes. One thread reads what it says and another writes what it hears, so that a program that stands still, or that
/// talks without listening, holds up nobody for longer than its time.
struct Program {
    child: Child,
    says: Receiver<Result<String, String>>,
    hears: SyncSender<String>,
    until: Instant,
}

/// So many lines wait in each direction at most.
const WAITING: usize = 64;

impl Program {
    fn start(command: &[String], patience: Duration) -> Result<Self, String> {
        let [program, arguments @ ..] = command else {
            return Err("the program to play stands behind --".into());
        };
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("{program}: {error}"))?;
        let mut from = BufReader::new(child.stdout.take().expect("a pipe"));
        let mut to = child.stdin.take().expect("a pipe");
        let (tell, says) = sync_channel(WAITING);
        std::thread::spawn(move || {
            while let Some(line) = next_line(&mut from) {
                if tell.send(line).is_err() {
                    break;
                }
            }
        });
        let (hears, told) = sync_channel::<String>(WAITING);
        std::thread::spawn(move || {
            for line in told {
                if to.write_all(line.as_bytes()).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            says,
            hears,
            until: Instant::now() + patience,
        })
    }

    fn late(&self) -> bool {
        Instant::now() >= self.until
    }

    /// Close its pipes and give it a moment to end by itself. The words say how it ended.
    fn end(self) -> Result<String, String> {
        let late = self.late();
        let Self {
            mut child,
            says,
            hears,
            ..
        } = self;
        drop((says, hears));
        let begin = Instant::now();
        while !late && begin.elapsed() < Duration::from_secs(5) {
            let ended = child.try_wait().map_err(|error| error.to_string())?;
            if let Some(status) = ended {
                return Ok(status.to_string());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        child
            .kill()
            .and_then(|()| child.wait())
            .map_err(|error| error.to_string())?;
        let why = if late {
            "its time was over"
        } else {
            "it still ran"
        };
        Ok(why.into())
    }
}

impl Player for Program {
    fn hear(&mut self, line: &str) {
        let mut line = format!("{line}\n");
        // Whoever does not listen any more may have said everything beforehand.
        while let Err(TrySendError::Full(back)) = self.hears.try_send(line) {
            if self.late() {
                return;
            }
            line = back;
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn say(&mut self) -> Option<Result<String, String>> {
        let left = self.until.saturating_duration_since(Instant::now());
        // A program that never stops talking has always said something.
        if left.is_zero() {
            return None;
        }
        self.says.recv_timeout(left).ok()
    }
}

/// One month of the program. If no more lines come before the end, the refinery runs on, and the words say when and why.
fn plays(
    command: &[String],
    patience: Duration,
    book: &Works,
    month: &Month<'_>,
) -> Result<(Played, Option<String>), String> {
    let mut program = Program::start(command, patience)?;
    if let Some(hidden) = &month.hidden {
        program.hear(&format!("{{\"commitment\":\"{}\"}}", hidden.commitment()));
    }
    let (played, gone) = play_with(book, month.works, &month.outside, &mut program)?;
    let ended = program.end()?;
    Ok((
        played,
        gone.map(|day| format!("no more lines on day {day}: {ended}")),
    ))
}

/// Play the whole set. Every line of the result goes to `say` as soon as it is known.
pub fn enter(
    book: &Works,
    set: Set,
    command: &[String],
    say: &mut dyn FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    if set.months < 2 {
        return Err("two months at least: one does not say how much they differ".into());
    }
    let mut manifest = set.design(book);
    let design = manifest.design_id();
    let block = SeedBlockId::parse("months").expect("a name");
    let key = BlockKey::derive(&design, &block);
    let seeds = set.seeds(&key);
    // Months with the same catalyst share their settled hours.
    let mut alike = BTreeMap::<u64, Works>::new();
    if set.sealed {
        for seed in &seeds {
            let hidden = Hidden::new(*seed);
            let catalyst = hidden.activity().to_bits();
            alike.entry(catalyst).or_insert_with(|| hidden.works(book));
        }
    }
    let kinds: Vec<_> = alike.values().collect();
    let menus = at_once(kinds.len(), |k| Ok(suited(book, kinds[k], &MENU)))?;
    let menus: BTreeMap<_, _> = alike.keys().zip(menus).collect();
    let months = seeds.iter().map(|seed| {
        let outside = Outside::new(*seed, set.days);
        let hidden = set.sealed.then(|| Hidden::new(*seed));
        let catalyst = hidden.as_ref().map(|hidden| hidden.activity().to_bits());
        let (works, menu) = match catalyst {
            Some(catalyst) => (&alike[&catalyst], menus[&catalyst].as_slice()),
            None => (book, MENU.as_slice()),
        };
        Month {
            works,
            menu,
            outside,
            hidden,
        }
    });
    let months: Vec<_> = months.collect();
    let before = at_once(months.len(), |k| {
        let Month {
            works,
            menu,
            outside,
            ..
        } = &months[k];
        let ceiling = Ceiling::new(works, menu, outside)?;
        let rivals = set
            .managers()
            .map(|manager| play_as(book, works, outside, manager));
        let rivals: Vec<Played> = rivals.into_iter().collect::<Result<_, _>>()?;
        Ok((ceiling, rivals))
    })?;
    let numbers: Vec<u8> = seeds.iter().flat_map(|seed| seed.to_le_bytes()).collect();
    let committed = SeedBlockCommitment::commit(&key, &numbers);
    let mut truths = Encoder::new();
    let (mut runs, mut results) = (Vec::new(), Vec::new());
    for (month, (_, rivals)) in months.iter().zip(&before) {
        if let Some(hidden) = &month.hidden {
            truths.field(hidden.commitment().as_bytes());
        }
        for played in rivals {
            runs.extend_from_slice(played.world.as_bytes());
            results.extend_from_slice(&played.earned().to_le_bytes());
        }
    }
    let cache = CastCache::commit(&[committed], &runs);
    manifest.commitments = Commitments {
        seed_blocks: vec![(block, committed.0)],
        truth: Digest32::of("forl.refinery-month.truths.v1", &truths.into_bytes()),
        baseline_results: BaselineResultsCommitment::commit(&cache, &results).0,
    };
    manifest
        .validate_m1()
        .map_err(|error| format!("{error:?}"))?;
    let battery = manifest.battery_id().0;
    let rival = set.rival();
    say(&format!(
        "{{\"battery\":\"{battery}\",\"design\":\"{}\",\"sealed\":{},\"months\":{},\"days\":{},\"rival\":{}}}",
        manifest.design_digest(),
        set.sealed,
        set.months,
        set.days,
        quoted(rival.name())
    ))?;
    let mut yours = Vec::new();
    for (k, (month, (ceiling, _))) in months.iter().zip(&before).enumerate() {
        let (played, gone) = plays(command, set.patience, book, month)?;
        say(&result(k as u64 + 1, "you", &played, Some(ceiling))?)?;
        if let Some(why) = gone {
            say(&format!(
                "{{\"month\":{},\"gone\":{}}}",
                k + 1,
                quoted(&why)
            ))?;
        }
        yours.push(played);
    }
    // Told only now, but fixed by the battery's name since the beginning.
    for (k, (ceiling, rivals)) in before.iter().enumerate() {
        for (manager, played) in set.managers().iter().zip(rivals) {
            say(&result(
                k as u64 + 1,
                manager.name(),
                played,
                Some(ceiling),
            )?)?;
        }
    }
    for (place, manager) in set.managers().into_iter().enumerate() {
        let less: Vec<_> = before
            .iter()
            .zip(&yours)
            .map(|((_, rivals), yours)| (yours.earned() - rivals[place].earned()) as f64 / 100.0)
            .collect();
        let beside = Beside::of(&less).ok_or("two months at least")?;
        say(&format!(
            "{{\"beside\":{},\"declared\":{},\"more_usd\":{:.0},\"give_or_take_usd\":{:.0},\"could_tell_usd\":{:.0},\"says\":\"{}\"}}",
            quoted(manager.name()),
            manager == rival,
            beside.more,
            beside.give_or_take,
            beside.could_tell,
            beside.says()
        ))?;
    }
    // Everybody's luck beside the usual manager, who sells all it has every morning.
    let usual = set.managers().iter().position(|one| *one == Manager::Usual);
    let usual = usual.ok_or("the usual manager plays every set")?;
    let mut luck = vec![Luck::default(); 1 + set.managers().len()];
    for ((month, (_, rivals)), yours) in months.iter().zip(&before).zip(&yours) {
        for (luck, played) in luck.iter_mut().zip([yours].into_iter().chain(rivals)) {
            luck.add(played, &rivals[usual], &month.outside);
        }
    }
    let names = ["you"].into_iter().chain(set.managers().map(Manager::name));
    for (name, luck) in names.zip(&luck) {
        say(&luck.told(name))?;
    }
    let numbers: Vec<_> = seeds.iter().map(|seed| format!("\"{seed}\"")).collect();
    say(&format!(
        "{{\"secret\":\"{}\",\"seeds\":[{}]}}",
        set.secret,
        numbers.join(",")
    ))
}

/// And what about a set of months.
/// What a program in a set has to know, without anything that holds only elsewhere.
pub fn rules(sealed: bool) -> String {
    let hidden = if sealed {
        format!("{}\n\n", outside::sealed_rules())
    } else {
        String::new()
    };
    format!(
        "\
{}

{hidden}This month is one of a set that was fixed before anybody played. No line tells its number, and none comes after the last day: what you earned is
told when the whole set is over. If you stop early, the refinery runs on as it was set and sells nothing, and the month counts. For the month you
have {MINUTES_A_DAY} minutes for each of its days.",
        outside::rules()
    )
}

pub fn help() -> String {
    format!(
        "\
refinery_month enter plays MONTHS months of DAYS days with a program. It starts PROGRAM once for each month and speaks with it over its standard input
and output, in the words above. Before the first month FORL's own managers have played all of them, and a line names the battery: the rules, the
months and what those managers earned are in that name. The program should beat {:?}, or in a sealed set {:?}. A month in which the
program ends too early counts too: the refinery runs on as it was set and sells nothing, and a line with \"gone\" says on which day that began and why. For a
month the program may take {MINUTES_A_DAY} minutes for each of its days. Then it is stopped, and the month counts in the same way.

At the end come the months of FORL's own managers, and a line for each manager says how many dollars a month more the program earned (more_usd), half of the 95% interval around that
(give_or_take_usd), and the least true difference that so many months show in four of five tries (could_tell_usd). \"cannot tell\" is no draw: it says
that zero lies in the interval. Only the declared rival's line was chosen before the program played. Then a line for each player says how much more
luck_usd it had a month than the usual manager, and the most that chance gives (by_chance_usd). Of a thousand players who know nothing ahead
one at most passes that, whatever they do. The last line has the secret and the numbers of the months. With that secret behind DAYS the same battery is made again, so that another program can play the same months.",
        Manager::Plans.name(),
        Manager::Learns.name()
    )
}
