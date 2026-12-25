#!/usr/bin/env bash
# BD-083 end to end: the real signer on this host, no agent-facing binary that reaches it, and no signature without a person.
#
#   1  the job budget is declared (FORL_JOB_CORES, FORL_JOB_MEM_GB, FORL_JOB_WALL_MIN); in a git checkout HEAD is the commit
#      that FORL_SOURCE_COMMIT names and no file differs from it; and the tests of forl-signer pass
#   2  `xtask check-deps` finds nobody in this workspace who names the signer, on any target; in the two planted workspaces
#      it names the agent binary that does. The signer's own scan with `cargo tree` says the same (a diagnostic only)
#   3  a mint whose input is no terminal refuses 303 `presence_step_missing`, exit 7, and writes no key
#   4  a mint in a terminal shows what is to be signed before its challenge, and with the challenge answered gives a key with
#      its attestation, and a session certificate. Both carry `NonDurableDev` and verify by the public key; with another key
#      class in the file neither does
#   5  a production key, a production ceremony and a signature slot refuse 304 `custody_adr_missing`, exit 7, each by name
#   6  the seed of that key stands in its own file, and in no other file that this script or the signer wrote, nor in anything
#      that the signer said on either stream
#
# Usage: scripts/e2e/bd_083_signer_custody.sh [OUT], with b3sum. Without git it takes FORL_SOURCE_COMMIT's word for the commit,
# and its first line says so. OUT (default evidence/BD-083) receives
# <triple>/{test_bd_083.txt,test_unit.txt,e2e.jsonl,authority.jsonl,refusal.jsonl,summary.json}. The keys that it makes stay
# in a temporary folder that it removes. The exit code is the failed step's number, 0 if none failed.
set -euo pipefail
cd "$(dirname "$0")/../.."
for v in FORL_JOB_CORES FORL_JOB_MEM_GB FORL_JOB_WALL_MIN; do
  if [ -z "${!v:-}" ]; then
    echo "bd_083_signer_custody: step 1: the job budget is undeclared ($v unset)" >&2
    exit 1
  fi
done
exec python3 -I - "${1:-evidence/BD-083}" <<'PY'
import datetime
import json
import os
import pathlib
import pty
import re
import select
import stat
import subprocess
import sys
import tempfile
import time

budget = {"cores": int(os.environ["FORL_JOB_CORES"]), "mem_gb": float(os.environ["FORL_JOB_MEM_GB"]),
          "wall_min": float(os.environ["FORL_JOB_WALL_MIN"])}
wide = ["--locked", "-j", str(budget["cores"])]
fixtures = pathlib.Path("tests/fixtures/bd_083")
scope = fixtures / "agent_binaries_m0.toml"
steps = []


def run(*args, given=None):
    return subprocess.run([str(arg) for arg in args], input=given, capture_output=True)


def text(*args):
    done = run(*args)
    if done.returncode:
        print(f"bd_083_signer_custody: {' '.join(args)}: {done.stderr.decode()}", file=sys.stderr)
        raise SystemExit(len(steps) + 1)
    return done.stdout.decode()


def b3(data):
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


triple = next(line[6:] for line in text("rustc", "-vV").splitlines() if line.startswith("host: "))
head = run("git", "rev-parse", "HEAD")
if head.returncode:
    revision, tree = os.environ.get("FORL_SOURCE_COMMIT", ""), "no git here: FORL_SOURCE_COMMIT names the commit"
else:
    head, tree = head.stdout.decode().strip(), "HEAD, and no file differs from it"
    revision = os.environ.get("FORL_SOURCE_COMMIT") or head
    out = str(pathlib.Path(sys.argv[1]))
    changed = [line for line in text("git", "status", "--porcelain", "--untracked-files=all").splitlines() if not line[3:].startswith(out)]
    if revision != head or changed:
        print(f"bd_083_signer_custody: step 1: this is not {revision}: HEAD is {head}, and {len(changed)} files differ from it: "
              f"{changed[:5]}", file=sys.stderr)
        raise SystemExit(1)
os.environ["FORL_SOURCE_COMMIT"] = revision
mine = pathlib.Path(sys.argv[1]) / triple
mine.mkdir(parents=True, exist_ok=True)
authority, refusals = mine / "authority.jsonl", mine / "refusal.jsonl"
for log in (authority, refusals):
    log.write_text("")
began = time.monotonic()


def step(number, name, inputs, output, findings, **more):
    """One line of the e2e log. The first step that found something ends the script with its number."""
    global began
    now = time.monotonic()
    steps.append({"profile": "e2e", "ts_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
                  "bead": "BD-083", "test": "bd_083_signer_custody", "step": f"{number} {name}", "revision": revision,
                  "inputs": inputs, "output": output, "exit": number if findings else 0, "findings": findings,
                  "duration_ms": round(1000 * (now - began)), "host": triple, "scope": "OneHost", "job_budget": budget, **more})
    began = now
    (mine / "e2e.jsonl").write_text("".join(json.dumps(line) + "\n" for line in steps))
    print(f"step {number}, {name}: {'; '.join(findings[:5]) or 'ok'}", more or "", flush=True)
    if findings:
        raise SystemExit(number)


# 1 ---- the tests
findings, digests, passed = [], {}, 0
for file, target in (("test_bd_083.txt", ["--test", "bd_083"]), ("test_unit.txt", ["--bin", "forl-signer"])):
    done = subprocess.run(["cargo", "test", *wide, "-p", "forl-signer", *target], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    said = done.stdout.decode()
    for path, name in ((os.environ.get("CARGO_TARGET_DIR"), "$CARGO_TARGET_DIR"), (os.getcwd(), ".")):
        said = said.replace(path, name) if path else said
    good = sum(int(line.split()[3]) for line in said.splitlines() if line.startswith("test result: ok."))
    log = f"# command: cargo test -p forl-signer {' '.join(target)}\n# revision: {revision}; host: {triple}\n{said}"
    (mine / file).write_text(log)
    digests[file] = b3(log.encode())
    passed += good
    if done.returncode or not good:
        findings.append(f"{file}: exit {done.returncode}, {good} passed")
step(1, "tests", {}, digests, findings, passed=passed, tree=tree)

# 2 ---- who reaches the signer
programs = {}
for package in ("forl-signer", "xtask"):
    built = run("cargo", "build", *wide, "-p", package, "--bin", package, "--message-format", "json")
    found = [json.loads(line).get("executable") for line in built.stdout.splitlines() if line.startswith(b"{")]
    programs[package] = next((path for path in reversed(found) if path), None)
    if built.returncode or not programs[package]:
        step(2, "reachability", {}, None, [built.stderr.decode()[-400:]])
signer = programs["forl-signer"]
RULE = "INV-SEC-01/signer"


def check_deps(*where):
    done = run(programs["xtask"], "check-deps", *where)
    lines = [json.loads(line) for line in done.stdout.splitlines()]
    return done, {(line["crate"], line["target"]) for line in lines if line.get("rule") == RULE}, lines[-1]


def scan(file):
    done = run(signer, "custody-scan", "--scope-file", file, "--workspace", ".", "--allow-uncreated-manifests")
    return done.returncode, json.loads(done.stdout) if done.stdout else {}


findings = []
live, seen, last = check_deps()
targets = sorted({closure["target"] for closure in last.get("closures", [])})
if live.returncode or seen or len(targets) < 3:
    findings.append(f"check-deps: exit {live.returncode}, {sorted(seen)}, targets {targets}")
code, report = scan(scope)
wanted = {row["name"] for row in report.get("entries", [])}
if code or not report.get("passed") or wanted != {"forl-cli", "forl-fsim-worker"}:
    findings.append(f"custody-scan: exit {code}, {report}")
with tempfile.TemporaryDirectory() as folder:
    nothing = pathlib.Path(folder) / "allow_nothing.toml"
    nothing.write_text("")
    for planted, agent, island in (("planted_agent_links_signer", "forl-cli", False), ("planted_island_links_signer", "forl-fsim-worker", True)):
        root = fixtures / planted
        done, seen, _ = check_deps("--root", root, "--registry", "registries/crates.toml", "--policy", "deny.toml", "--allowlist", nothing)
        if done.returncode != 8 or seen != {(agent, target) for target in targets}:
            findings.append(f"{planted}: check-deps exit {done.returncode}, {sorted(seen)}; {done.stderr.decode()[-300:]}")
        rows = {"forl-cli": "Cargo.toml", "forl-fsim-worker": "workers/fsim-worker/Cargo.toml", agent: f"{root}/Cargo.toml"}
        listed = pathlib.Path(folder) / f"{planted}.toml"
        listed.write_text("".join(f'[[binary]]\nname = "{name}"\nmanifest = "{path}"\nphase = "M0"\n' for name, path in rows.items()))
        code, said = scan(listed)
        status = {row["name"]: row["status"] for row in said.get("entries", [])}
        if code != 8 or status.get(agent) != "reverse_edge_found":
            findings.append(f"{planted}: custody-scan exit {code}, {status}")
step(2, "reachability", {str(scope): b3(scope.read_bytes()), "Cargo.lock": b3(pathlib.Path("Cargo.lock").read_bytes())},
     b3(live.stdout), findings, targets=targets, agent_binaries=[{k: row[k] for k in ("name", "manifest", "island", "status", "cargo_tree_digest")}
                                                                 for row in report["entries"]])

with tempfile.TemporaryDirectory() as folder:
    folder = pathlib.Path(folder)
    logs = ["--refusal-log", refusals, "--authority-log", authority]
    times = ["--issued", 1_760_000_000, "--expires", 1_760_028_800]
    who = ["--role", "OpsManager", "--scope", "SITE-000412"]
    heard = []

    def ask(*args, given=None):
        """The program without a terminal. What it says is kept for step 6."""
        done = run(signer, *args, given=given)
        heard.extend([done.stdout, done.stderr])
        return done

    def refused(findings, name, done, code, subcase, *words):
        """`done` has to be the registered refusal, and its text has to hold `words`."""
        said = json.loads(done.stdout) if done.stdout.startswith(b"{") else {}
        seen = (done.returncode, said.get("code"), said.get("subcase"), all(word in said.get("what", "") for word in words))
        if seen != (7, f"FORL-REF-{code}", subcase, True):
            findings.append(f"{name}: exit {done.returncode}, {done.stdout.decode()[:300]}")

    def in_terminal(*args):
        """The program in a terminal of its own, and somebody who reads the challenge there and types it back."""
        master, slave = pty.openpty()
        child = subprocess.Popen([str(arg) for arg in args], stdin=slave, stdout=slave, stderr=slave, close_fds=True)
        os.close(slave)
        said, answered, until = b"", False, time.monotonic() + 300
        while time.monotonic() < until:
            if select.select([master], [], [], 0.1)[0]:
                try:
                    more = os.read(master, 4096)
                except OSError:  # Linux, once the program has closed its end
                    break
                if not more:  # macOS, the same
                    break
                said += more
                asked = re.search(rb"PRESENCE-CHALLENGE ([0-9a-f]{12}) ", said)
                if asked and not answered:
                    os.write(master, asked[1] + b"\n")
                    answered = True
            elif child.poll() is not None:
                break
        os.close(master)
        heard.append(said)
        lines = [line for line in said.decode().splitlines() if line.startswith("{")]
        return child.wait(timeout=60), json.loads(lines[-1]) if lines else {}

    # 3 ---- no terminal, no key
    findings, key = [], folder / "never.key.json"
    done = ask("mint-dev-key", "--key-id", "dev-none", *who, *times, "--out-key", key, *logs, given=b"000000000000\n")
    refused(findings, "mint-dev-key", done, 303, "presence_step_missing")
    if key.exists():
        findings.append("a key was written")
    step(3, "no terminal", {}, b3(done.stdout), findings, refusal_codes=[303])

    # 4 ---- a key and a certificate, by a person
    findings, key, attestation = [], folder / "dev.key.json", folder / "attestation.json"
    code, minted = in_terminal(signer, "mint-dev-key", "--key-id", "dev-1", *who, *times, "--out-key", key,
                               "--out-attestation", attestation, *logs)
    public = minted.get("public_key", {})
    if code or not key.exists() or stat.S_IMODE(key.stat().st_mode) != 0o600 or public.get("algorithm") != "Ed25519":
        findings.append(f"mint-dev-key: exit {code}, {minted or heard[-1].decode()[-300:]}")
    cert = folder / "cert.json"
    code, signed = in_terminal(signer, "mint-session-cert", "--key", key, "--id", "cert-1", *who, *times,
                               "--device-pub", public.get("public_key_hex", ""), "--out", cert, *logs)
    classes = {public.get("key_class"), minted.get("attestation", {}).get("key_class"), signed.get("artifact", {}).get("key_class")}
    if code or classes != {"NonDurableDev"}:
        findings.append(f"mint-session-cert: exit {code}, key classes {classes}")
    for said, made in ((heard[-2], minted.get("attestation", {})), (heard[-1], signed.get("artifact", {}))):
        shown = said.decode().partition("PRESENCE-CHALLENGE ")[0]
        hidden = [name for name in ("kind", "artifact_id", "role", "scope", "subject_digest", "device_public_key_hex", "issued_utc_secs",
                                    "expires_utc_secs", "signer_fingerprint") if str(made.get(name, "missing")) not in shown]
        if hidden:
            findings.append(f"{made.get('kind')}: not on the screen before the challenge: {hidden}")
    for artifact in (attestation, cert):
        durable = folder / f"durable-{artifact.name}"
        durable.write_text(artifact.read_text().replace('"NonDurableDev"', '"Durable"'))
        for file, wanted in ((artifact, 0), (durable, 7)):
            done = ask("verify-artifact", "--artifact", file)
            if done.returncode != wanted:
                findings.append(f"{file.name}: exit {done.returncode}, {done.stdout.decode()}")
    receipts = [made.get("wire_receipt", {}).get("reproducibility_receipt_digest") for made in (minted, signed)]
    step(4, "dev key and session certificate", {}, receipts, findings, key_class=sorted(classes - {None}),
         public_key_fingerprint=public.get("fingerprint"))

    # 5 ---- nothing durable
    findings = []
    for operation in ("create_production_key", "run_production_ceremony", "activate_signature_slot"):
        done = ask(operation.replace("_", "-"), "--owner-rulings", "registries/owner_rulings.toml", *logs)
        refused(findings, operation, done, 304, "custody_adr_missing", operation, "OPEN-OWN-19")
    rulings = pathlib.Path("registries/owner_rulings.toml")
    step(5, "production operations", {str(rulings): b3(rulings.read_bytes())}, b3(refusals.read_bytes()), findings, refusal_codes=[304])

    # 6 ---- the seed stays in its file
    seed = json.loads(key.read_text())["secret_seed_hex"]
    summary = {"bead": "BD-083", "revision": revision, "host": triple, "steps": len(steps) + 1, "agent_binaries": steps[1]["agent_binaries"],
               "check_deps_targets": targets, "check_deps_output_blake3": steps[1]["output"], "key_class": "NonDurableDev",
               "authority_blake3": b3(authority.read_bytes()), "refusal_blake3": b3(refusals.read_bytes())}
    (mine / "summary.json").write_text(json.dumps(summary, indent=1) + "\n")
    files = sorted(path for place in (mine, folder) for path in place.iterdir() if path.is_file() and path != key)
    findings = [f"the seed stands in {path.name}" for path in files if seed in path.read_text()]
    findings += ["the signer said the seed" for said in heard if seed.encode() in said]
    # Two streams of eight calls without a terminal, and the screens of two calls in one; the two artifacts, each as it was
    # made and with another class, and the six files of this script.
    if (len(seed), len(heard), len(files)) != (64, 18, 10):
        findings.append(f"a seed of {len(seed)} digits, {len(heard)} things said, {len(files)} files")
    counts = [len(log.read_text().splitlines()) for log in (authority, refusals)]
    if counts != [6, 4]:
        findings.append(f"{counts} lines in the two logs")
    step(6, "no secret said", {}, b3((mine / "summary.json").read_bytes()), findings, files=len(files))
PY
