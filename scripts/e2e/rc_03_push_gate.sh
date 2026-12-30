#!/usr/bin/env bash
# RC-03.1 end to end: the push gate on real commits and on commits that try to get past it.
#
#   rc_03_push_gate.sh CLONE [PART...]
#
# CLONE is a clean clone of this repository that nothing else uses; the gate checks commits out in it. The gate is built from the commit that CLONE
# stands on, and every commit that is made here stands on that one. Parts, all by default, each on its own:
#
#   history  4dc6365 did not compile, and its parent 0afab5d did
#   refused  a raised count, one with its own ruling, a slow program, checks off, lints off in four ways, tests that vanish
#   dirty    a clone with a stray file gives no verdict; without a host that answers the wrapper says `unverified`, and the push hook stops
#   weaker   a gate without one of its steps misses that step's fault, and one that refuses everything does not pass its own commit
#   kinds    faults in a documentation test, in a crate that depends on the changed one, a new crate without a contract, a lock file that does not
#            fit; and three commits as they should be: of the documentation, of a crate that no other needs, and one that lowers a count
#   hosts    two hosts that judge at the same time lose no receipt; their `ssh` and their gate are stand-ins, the wrapper is the real one
#
# Exit 0 if every commit got the answer it should, 8 if not, 5 if something cannot be built, 9 if it was called wrongly.
set -uo pipefail
[ $# -ge 1 ] || { echo "usage: rc_03_push_gate.sh CLONE [PART...]" >&2; exit 9; }
cd "$1" || exit 9
shift
root=$PWD
[ $# -gt 0 ] || set -- history refused dirty weaker kinds hosts
export CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_OVERFLOW_CHECKS=true CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=true
[ -z "$(git status --porcelain)" ] || { echo "rc_03: $root is not clean" >&2; exit 9; }
head=$(git rev-parse HEAD)
built=$(cargo build --locked -p xtask --message-format=json | sed -n 's/.*"executable":"\([^"]*\/xtask\)".*/\1/p' | tail -n 1)
[ -x "$built" ] || { echo "rc_03: xtask was not built" >&2; exit 5; }
gate="$built-e2e"
cp "$built" "$gate"
wrong=0

# commit_of WHAT PYTHON: a commit on HEAD after PYTHON has changed the tree; `edit(path, old, new)` replaces text that stands there once.
commit_of() {
  git checkout -q --detach "$head"
  python3 -I -B -c "
import pathlib
def edit(path, old, new):
    file = pathlib.Path(path); text = file.read_text()
    assert text.count(old) == 1, (path, old, text.count(old))
    file.write_text(text.replace(old, new))
$2" || { echo "rc_03: cannot plant: $1" >&2; exit 5; }
  git add -A && git -c user.name=rc-03 -c user.email=rc-03@localhost commit -q -m "${3:-no-bead: $1}" || exit 5
  git rev-parse HEAD
}

# expect EXIT TEXT WHAT ARGS...: asks the gate and holds its exit, and what it says, against what they should be.
expect() {
  local exit=$1 text=$2 what=$3 said code
  shift 3
  said=$("$gate" prepush "$@" --root "$root" 2>&1)
  code=$?
  if [ $code = "$exit" ] && grep -qF -- "$text" <<< "$said"; then
    echo "ok: $what: exit $code, \"$text\""
  else
    echo "WRONG: $what: exit $code, not $exit with \"$text\""
    tail -n 12 <<< "$said"
    wrong=$((wrong + 1))
  fi
}

T=crates/forl-warrant/tests/bd_082.rs
TEST=moc_402_all_covered_changes_refuse_and_ha_moc_approve_passes
for part in "$@"; do
  echo "== $part"
  case $part in
    history)
      expect 8 "does not compile: E0283 crates/forl-world/examples/linefill_dispatch.rs:338:" "4dc6365 is refused" 4dc6365 --base 0afab5d --only clippy
      said=$("$gate" prepush 0afab5d --base 0afab5d~1 --only clippy --root "$root" 2>&1)
      if grep -q "does not compile" <<< "$said" || ! grep -q "^clippy: " <<< "$said"; then
        echo "WRONG: 0afab5d compiled"; tail -n 5 <<< "$said"; wrong=$((wrong + 1))
      else
        echo "ok: 0afab5d compiles; its clippy step: $(grep "^clippy: " <<< "$said")"
      fi
      ;;
    refused)
      raise='edit("xtask/push_gate.toml", "[allowed]\n", "[allowed]\n\"lint docs\" = 3\n")'
      c=$(commit_of "a raised count" "$raise")
      expect 8 '`lint docs` rises from 0 to 3' "a raised count" "$c" --base "$head" --only rules
      c=$(commit_of "a slow program" 'edit("xtask/push_gate.toml", "[slow]\n", "[slow]\n\"forl-warrant/bd_082\" = \"it is slow\"\n")')
      expect 8 '`forl-warrant/bd_082` becomes a slow program' "a slow program without the owner" "$c" --base "$head" --only rules
      for check in overflow-checks debug-assertions; do
        c=$(commit_of "$check off" "edit('Cargo.toml', '[workspace.lints.rust]\n', '[profile.dev]\n$check = false\n\n[workspace.lints.rust]\n')")
        expect 8 "Cargo.toml sets profile.dev.$check" "$check off" "$c" --base "$head" --only rules
      done
      c=$(commit_of "a crate without the lint table" "edit('crates/forl-warrant/Cargo.toml', '[lints]\nworkspace = true\n', '')")
      expect 8 "forl-warrant/Cargo.toml does not take the workspace's lint table" "a crate without the lint table" "$c" --base "$head" --only rules
      c=$(commit_of "a lint off" "edit('Cargo.toml', '[workspace.lints.clippy]\n', '[workspace.lints.clippy]\nmodulo_one = \"allow\"\n')")
      expect 8 '`lint-table clippy::modulo_one` decides how' "a lint switched off for the workspace" "$c" --base "$head" --only rules
      c=$(commit_of "clippy.toml" "pathlib.Path('clippy.toml').write_text('too-many-arguments-threshold = 99\n')")
      expect 8 '`clippy.toml` decides how' "a clippy.toml that makes a lint blind" "$c" --base "$head" --only rules
      c=$(commit_of "a lint off without a reason" "edit('$T', 'fn $TEST() {\n', '#[allow(clippy::modulo_one)]\nfn $TEST() {\n')")
      expect 8 "forl-warrant: 1 attributes in the changed files" "a lint switched off without a reason" "$c" --base "$head" --only rules
      c=$(commit_of "a lint off with a reason" "edit('$T', 'fn $TEST() {\n', '#[allow(clippy::modulo_one, reason = \"planted\")]\nfn $TEST() {\n')")
      expect 0 "rules: 0 findings" "one lint switched off with a reason" "$c" --base "$head" --only rules
      # What the owner has decided stands on origin/main, so here on the commit that the next one is held against.
      ruling="file = pathlib.Path('registries/loc_budget.toml'); file.write_text(file.read_text() + '\n[[amendment]]\nid = \"PLANTED-1\"\nnew_scope = \"push-gate: lint docs\"\n')"
      record="pathlib.Path('docs/adr/ADR-999-planted.md').write_text('# ADR-999\n\n- **Status:** accepted\n\nPLANTED-1.\n')"
      # The same row and record count for nothing in the commit that they would let pass.
      c=$(commit_of "a raised count with its own ruling" "$raise
$ruling
$record")
      expect 8 '`lint docs` rises from 0 to 3' "a raised count that brings its own ruling" "$c" --base "$head" --only rules
      real=$head
      for said in "8 without its decision record" "0 with it"; do
        head=$real
        [ "${said%% *}" = 8 ] && both="$ruling" || both="$ruling
$record"
        head=$(commit_of "a row of the owner" "$both")
        text='`lint docs` rises from 0 to 3'
        [ "${said%% *}" = 8 ] || text="rules: 0 findings"
        c=$(commit_of "a raised count" "$raise")
        expect "${said%% *}" "$text" "a count that the owner's row raises, ${said#* }" "$c" --base "$head" --only rules
      done
      head=$real
      gone="forl-warrant/bd_082::$TEST ran on origin/main and does not run here"
      c=$(commit_of "an ignored test" "edit('$T', 'fn $TEST() {\n', '#[ignore]\nfn $TEST() {\n')")
      expect 8 "$gone" "an ignored test" "$c" --base "$head" --only tests
      c=$(commit_of "a deleted test" "edit('$T', '#[test]\nfn $TEST() {\n', '#[allow(dead_code)]\nfn $TEST() {\n')")
      expect 8 "$gone" "a deleted test" "$c" --base "$head" --only tests
      c=$(commit_of "tests switched off" "edit('crates/forl-warrant/Cargo.toml', '[lints]\n', '[[test]]\nname = \"bd_082\"\ntest = false\n\n[lints]\n')")
      expect 8 "$gone" "a test program switched off in the manifest" "$c" --base "$head" --only tests
      # Not the test above: a planted fault of the gate's list stands in it, and the list has to fit the tree.
      other=four01_precedes_grant_steps_and_phase_keyed_payloads_match_rulings
      c=$(commit_of "a renamed test" "edit('$T', 'fn $other() {\n', 'fn four01_first() {\n')" "no-bead: a renamed test

replaces-test: forl-warrant/bd_082::$other => forl-warrant/bd_082::four01_first")
      expect 0 "tests: 0 findings" "a renamed test whose commit names its replacement" "$c" --base "$head" --only tests
      c=$(commit_of "a failing test" "edit('$T', 'fn $TEST() {\n', 'fn $TEST() {\n    assert_eq!(1 + 1, 3);\n')")
      expect 8 "test forl-warrant/bd_082::$TEST fails" "a failing test" "$c" --base "$head" --only tests
      ;;
    dirty)
      git checkout -q --detach "$head"
      : > a_stray_file
      expect 5 "the gate's clone is not clean" "a stray file in the gate's clone" "$head" --base "$head" --only rules
      python3 -I -c 'import os; os.remove("a_stray_file")'
      expect 0 "rules: 0 findings" "the same commit without it" "$head" --base "$head" --only rules
      # A clone of a clone may know no origin/main, and the wrapper asks for one before it asks a host.
      git rev-parse -q --verify origin/main > /dev/null || git update-ref refs/remotes/origin/main "$head"
      for hosts in "" "nobody.invalid:/nowhere"; do
        said=$(FORL_GATE_HOSTS="$hosts" bash scripts/gate/prepush.sh "$head" 2>&1)
        code=$?
        if [ $code = 6 ] && grep -q "unverified: no host judged $head" <<< "$said"; then
          echo "ok: hosts \"$hosts\": exit 6, unverified"
        else
          echo "WRONG: hosts \"$hosts\": exit $code"; echo "$said"; wrong=$((wrong + 1))
        fi
      done
      # The hook that a clone may install, on real pushes into an empty repository.
      bare=$(mktemp -d) && git init -q --bare "$bare" || exit 5
      push=(git -c core.hooksPath=scripts/gate push -q "$bare")
      if FORL_GATE_HOSTS="" "${push[@]}" "$head:refs/heads/main" 2> /dev/null || [ -n "$(git ls-remote "$bare")" ]; then
        echo "WRONG: the hook lets a commit onto main that nobody has judged"; wrong=$((wrong + 1))
      else
        echo "ok: the hook stops a push to main that nobody has judged"
      fi
      if FORL_GATE_HOSTS="" "${push[@]}" "$head:refs/heads/another" 2> /dev/null; then
        echo "ok: the hook lets a push to another branch pass"
      else
        echo "WRONG: the hook stops a push to another branch"; wrong=$((wrong + 1))
      fi
      ;;
    weaker)
      # Each step still runs, and its findings are thrown away: without the call, clippy would refuse the dead code and the planted faults would not be asked.
      for step in rules format clippy lints; do
        call="$step()"
        [ $step != rules ] || call="rules(only.is_none())"
        c=$(commit_of "no $step" "edit('xtask/src/cli/prepush_cmd.rs', '\"$step\" => run.$call?,', '\"$step\" => run.$call.map(|_| Vec::new())?,')")
        expect 8 "does not refuse fault" "a gate without its step $step" "$c" --base "$head" --only gate
      done
      c=$(commit_of "no tests" "edit('xtask/src/cli/prepush_cmd.rs', '_ => run.tests(known.as_ref().expect(\"read above\"), &mut tests)?,', '_ => {\n                run.tests(known.as_ref().expect(\"read above\"), &mut tests)?;\n                Vec::new()\n            }')")
      expect 8 "does not refuse fault" "a gate without its tests" "$c" --base "$head" --only gate
      c=$(commit_of "always red" "edit('xtask/src/cli/prepush_cmd.rs', '\"format\" => run.format()?,', '\"format\" => vec![\"no\".to_owned()],')")
      expect 8 "does not pass its own commit" "a gate that refuses everything" "$c" --base "$head" --only gate
      ;;
    kinds)
      c=$(commit_of "a documentation test" 'edit("crates/forl-warrant/src/lib.rs", "pub mod boundary;\n", "/// ```\n/// assert_eq!(1 + 1, 3);\n/// ```\npub mod boundary;\n")')
      expect 8 "test documentation: exit 101: test crates/forl-warrant/src/lib.rs" "a failing test in the documentation" "$c" --base "$head" --only tests
      c=$(commit_of "a dependent crate" 'check = "        if let VerificationOrigin::CiRun { id, .. } = &self.verified_by {\n"
planted = "return Err(WireError::Invalid { frame: RECEIPT_SCHEMA, field: \"verified_by\", detail: \"planted\" });"
edit("crates/forl-wire/src/receipt.rs", check, "        if matches!(self.verified_by, VerificationOrigin::LocalSelfVerified) {\n            " + planted + "\n        }\n" + check)')
      expect 8 "test forl-signer/bd_083::mint_with_presence_dev_key_tag_bound_and_wire_receipt_valid fails" "a change that a dependent crate's test notices" \
        "$c" --base "$head" --only tests
      c=$(commit_of "a crate without a contract" 'new = pathlib.Path("crates/forl-planted"); (new / "src").mkdir(parents=True)
(new / "src/lib.rs").write_text("//! Planted.\n#![forbid(unsafe_code)]\n")
manifest = pathlib.Path("crates/forl-wire/Cargo.toml").read_text().split("[dependencies]")[0].replace("forl-wire", "forl-planted")
(new / "Cargo.toml").write_text(manifest + "[lints]\nworkspace = true\n")
member = "    \"crates/forl-warrant\",\n"
edit("Cargo.toml", member, member.replace("warrant", "planted") + member)
package = "[[package]]\nname = \"forl-qty\"\nversion = \"0.0.0\"\n"
edit("Cargo.lock", package, package.replace("qty", "planted") + "\n" + package)')
      expect 8 "crates/forl-planted/CONTRACT.md" "a new crate without a contract" "$c" --base "$head" --only lints
      c=$(commit_of "a lock file that does not fit" 'package = "name = \"forl-warrant\"\nversion = \"0.0.0\"\ndependencies = [\n"
edit("Cargo.lock", package + " \"forl-claim\",\n", package)')
      every=rules,format,clippy,lints,tests
      expect 8 "--locked" "a lock file that does not fit the manifests" "$c" --base "$head" --only $every

      c=$(commit_of "documentation" 'file = pathlib.Path("docs/delivery/bridge_plan.md"); file.write_text(file.read_text() + "\nOne more sentence.\n")')
      expect 0 "tests: 0 findings" "a commit of the documentation alone" "$c" --base "$head" --only $every
      c=$(commit_of "a leaf crate" 'edit("crates/forl-warrant/src/lib.rs", "pub mod boundary;\n", "/// Where the plant begins.\npub mod boundary;\n")')
      expect 0 "tests: 0 findings" "a commit of a crate that no other needs" "$c" --base "$head" --only $every
      c=$(commit_of "a lower count" 'import subprocess
name = "crates/forl-plan/src/gap.rs"
subprocess.run(["rustfmt", "--edition", "2024", name], check=True)
edit("xtask/push_gate.toml", f"\"format {name}\" = 1\n", "")')
      expect 0 "clippy: 0 findings" "a commit that lowers a count" "$c" --base "$head" --only rules,format,clippy
      ;;
    hosts)
      one=$(commit_of "one" 'file = pathlib.Path("README.md"); file.write_text(file.read_text() + "one\n")')
      two=$(commit_of "two" 'file = pathlib.Path("README.md"); file.write_text(file.read_text() + "two\n")')
      git checkout -q --detach "$head"
      git rev-parse -q --verify origin/main > /dev/null || git update-ref refs/remotes/origin/main "$head"
      place=$(mktemp -d) && mkdir "$place/bin" || exit 5
      cat > "$place/bin/ssh" << 'STAND_IN'
#!/bin/sh
# Every host is this one: the options and the host's name are left out.
while [ "$1" = -o ]; do shift 2; done
shift
exec sh -c "$*"
STAND_IN
      cat > "$place/gate" << 'STAND_IN'
#!/bin/sh
# Called as the gate is: prepush COMMIT --base BASE --root . The lane runner also asks it for a receipt of its own.
[ "$1" = prepush ] || exit 0
sleep 3
git -c user.name=rc-03 -c user.email=rc-03@localhost notes --ref=forl-gate add -f -m '{"verdict":"pass"}' "$2" 2> /dev/null
STAND_IN
      chmod +x "$place/bin/ssh" "$place/gate"
      for host in a b; do
        mkdir "$place/$host" && git clone -q --no-checkout "$root" "$place/$host/clone" && cp "$place/gate" "$place/$host/gate" || exit 5
      done
      ask() {
        local from
        from=$(git rev-parse origin/main)
        ! git merge-base --is-ancestor "$2" "$from" || from=$(git rev-parse "$2~1")
        git cat-file -e "$from:xtask/src/prepush.rs" 2> /dev/null || from=$2
        echo "$from" > "$place/$1/gate.of"
        PATH="$place/bin:$PATH" FORL_GATE_HOSTS="$1:$place/$1" bash scripts/gate/prepush.sh "$2" >> "$place/$1.txt" 2>&1
      }
      ask a "$one" &
      ask b "$two" &
      wait
      # A host that is asked later gets what the other one wrote. This commit may be on main already, and that is no reason for no answer.
      ask a "$head" || { echo "WRONG: a commit that is on main is not judged"; tail -n 3 "$place/a.txt"; wrong=$((wrong + 1)); }
      for clone in "$root" "$place/a/clone"; do
        for c in "$one" "$two"; do
          if git -C "$clone" notes --ref=forl-gate show "$c" 2> /dev/null | grep -q '"pass"'; then
            echo "ok: $clone has the receipt of $c"
          else
            echo "WRONG: $clone has no receipt of $c"; tail -n 3 "$place/a.txt" "$place/b.txt"; wrong=$((wrong + 1))
          fi
        done
      done
      ;;
    *) echo "rc_03: no part $part" >&2; exit 9 ;;
  esac
done
git checkout -q --detach "$head"
echo "wrong answers: $wrong"
[ $wrong = 0 ] || exit 8
