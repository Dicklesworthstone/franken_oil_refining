//! BD-158, INV-WAR-3 over the workspace: no function takes something of a season and gives back authority at the real site. `forl-vv`'s `inv_war_3`
//! holds the conversions; a function with a name of its own could stand in any crate that knows both types. This lives in xtask because it reads
//! files.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use syn::visit::{self, Visit};
use xtask::unsafe_lint::files;

/// What lets an effect happen at the real site, or stands for somebody who may.
const AUTHORITY: [&str; 7] = [
    "ApproverSessionCert",
    "AuthorityProof",
    "AuthorityRoot",
    "DelegationGrant",
    "HumanAuthorityToken",
    "Ratification",
    "WarrantCheckReceipt",
];
/// A move of a season is checked as an intent too, one that names the gym as its universe. `forl-gym` makes those (§60.3), and nobody below it.
const INTENT: &str = "EffectIntent";
const NO_INTENT_IN: [&str; 2] = ["forl-gym-contract", "forl-warrant"];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn read(file: &Path) -> String {
    std::fs::read_to_string(file).unwrap()
}

/// The names of the public types that a source declares, those of its macros among them.
fn declared(source: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let code = source.lines().map(str::trim_start);
    let code: Vec<&str> = code.filter(|line| !line.starts_with("//")).collect();
    for line in &code {
        for start in ["pub struct ", "pub enum "] {
            let name = line.strip_prefix(start).unwrap_or_default();
            let end = name.find(|c: char| !c.is_ascii_alphanumeric());
            out.insert(name[..end.unwrap_or(name.len())].to_owned());
        }
    }
    // `token!(A, B);` and its like declare one type for each name.
    for start in ["token!(", "digest_ref!(", "opaque!("] {
        for list in code.join("\n").split(start).skip(1) {
            let list = list.split(')').next().unwrap();
            out.extend(list.split(',').map(|name| name.trim().to_owned()));
        }
    }
    out.retain(|name| name.starts_with(|c: char| c.is_ascii_uppercase()));
    out
}

/// Every type of a season. A name that the checker uses as well, such as `AgentPrincipal`, says nothing and is left out.
fn of_a_season() -> BTreeSet<String> {
    let all = |dir: &str| -> BTreeSet<String> {
        let sources = files(&root().join(dir), ".rs");
        sources.iter().flat_map(|f| declared(&read(f))).collect()
    };
    let gym = root().join("crates/forl-warrant/src/gym.rs");
    let lane = declared(&read(&gym));
    let mut names = &all("crates/forl-gym-contract/src") - &all("crates/forl-warrant/src");
    names.extend(lane);
    names.insert("GymApproval".into());
    names
}

/// The functions of one source that lead from a season to one of the `barred` types.
struct Crossings<'a> {
    season: &'a BTreeSet<String>,
    barred: &'a [&'a str],
    /// The type whose `impl` this is.
    own: Option<BTreeSet<String>>,
    found: Vec<String>,
}

#[derive(Default)]
struct Names(BTreeSet<String>);

impl<'a> Visit<'a> for Names {
    fn visit_ident(&mut self, name: &'a proc_macro2::Ident) {
        self.0.insert(name.to_string());
    }
}

impl Crossings<'_> {
    fn signature(&mut self, sig: &syn::Signature) {
        let (mut from, mut to) = (Names::default(), Names::default());
        // `impl Into<GymApproval>` may stand in the list of generics too.
        from.visit_generics(&sig.generics);
        for input in &sig.inputs {
            match input {
                syn::FnArg::Receiver(_) => {
                    from.0.insert("Self".into());
                }
                syn::FnArg::Typed(arg) => from.visit_type(&arg.ty),
            }
        }
        to.visit_return_type(&sig.output);
        for names in [&mut from.0, &mut to.0] {
            if names.remove("Self") {
                names.extend(self.own.iter().flatten().cloned());
            }
        }
        let barred = self.barred.iter().filter(|name| to.0.contains(**name));
        for (one, other) in
            barred.flat_map(|b| from.0.intersection(self.season).map(move |s| (s, b)))
        {
            self.found.push(format!("{}: {one} to {other}", sig.ident));
        }
    }
}

impl<'a> Visit<'a> for Crossings<'_> {
    fn visit_item_impl(&mut self, item: &'a syn::ItemImpl) {
        let mut own = Names::default();
        own.visit_type(&item.self_ty);
        let before = self.own.replace(own.0);
        visit::visit_item_impl(self, item);
        self.own = before;
    }

    fn visit_signature(&mut self, sig: &'a syn::Signature) {
        self.signature(sig);
        visit::visit_signature(self, sig);
    }
}

fn crossings(source: &str, season: &BTreeSet<String>, barred: &[&str]) -> Vec<String> {
    let mut look = Crossings {
        season,
        barred,
        own: None,
        found: Vec::new(),
    };
    look.visit_file(&syn::parse_file(source).unwrap_or_else(|e| panic!("not Rust: {e}")));
    look.found
}

#[test]
fn no_function_leads_from_a_season_to_authority() {
    let season = of_a_season();
    for name in [
        "AuthorityClass",
        "GymMandate",
        "SeasonId",
        "SeatSpec",
        "SimPrincipalId",
    ] {
        assert!(season.contains(name), "{name}: {season:?}");
    }
    assert!(season.len() > 120, "{}", season.len());
    let crates = std::fs::read_dir(root().join("crates")).unwrap();
    let crates = crates.map(|entry| entry.unwrap().path());
    let parts: Vec<PathBuf> = crates.chain([root().join("xtask")]).collect();
    let (mut count, mut hits) = (0, Vec::new());
    for part in parts {
        let name = part.file_name().unwrap().to_str().unwrap();
        let mut barred = AUTHORITY.to_vec();
        if NO_INTENT_IN.contains(&name) {
            barred.push(INTENT);
        }
        for dir in ["src", "examples", "benches"] {
            for file in files(&part.join(dir), ".rs") {
                count += 1;
                let found = crossings(&read(&file), &season, &barred).into_iter();
                hits.extend(found.map(|what| format!("{}: {what}", file.display())));
            }
        }
    }
    assert!(count > 300, "the scan reached {count} files only");
    assert!(hits.is_empty(), "INV-WAR-3: {hits:#?}");
}

#[test]
fn a_planted_way_is_found_and_an_honest_one_is_not() {
    let season = BTreeSet::from(["GymApproval".to_owned(), "SeasonId".to_owned()]);
    let barred = ["AuthorityProof", INTENT];
    let found = |source: &str| crossings(source, &season, &barred);
    for planted in [
        "impl From<GymApproval> for AuthorityProof { fn from(by: GymApproval) -> Self { todo!() } }",
        "impl GymApproval { pub fn proof(&self) -> Option<AuthorityProof> { None } }",
        "impl AuthorityProof { pub fn of(by: &GymApproval) -> Self { todo!() } }",
        "mod inner { fn f(all: Vec<(u8, GymApproval)>) -> Result<Box<AuthorityProof>, ()> { Err(()) } }",
        "trait T { fn f(season: SeasonId) -> AuthorityProof; }",
        "fn f<A: Into<GymApproval>>(by: A) -> EffectIntent { todo!() }",
        "fn f(by: impl AsRef<GymApproval>) -> forl_warrant::AuthorityProof { todo!() }",
    ] {
        assert_eq!(found(planted).len(), 1, "{planted}: {:?}", found(planted));
    }
    for honest in [
        "fn f(by: GymApproval) -> bool { let _: Option<AuthorityProof> = None; true }",
        "impl From<HumanAuthorityToken> for AuthorityProof { fn from(t: HumanAuthorityToken) -> Self { todo!() } }",
        "impl AuthorityProof { pub fn season(&self) -> SeasonId { todo!() } }",
        "fn f(card: DecisionCard) -> EffectIntent { todo!() }",
    ] {
        assert_eq!(found(honest), [""; 0], "{honest}");
    }
}
