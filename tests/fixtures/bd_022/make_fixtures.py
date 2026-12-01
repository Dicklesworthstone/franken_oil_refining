#!/usr/bin/env python3
"""Write the BD-022 fixtures: honest and planted close cases for `xtask lint close-reasons`.

Run from the repository root: `python3 tests/fixtures/bd_022/make_fixtures.py`. It is deterministic (fixed UTCs, no
randomness) and only writes or overwrites files under tests/fixtures/bd_022/; it never deletes. The output is
committed, and the tests and the e2e script read it.

Layout:
- `policy.toml`: the fixture policy. Its [reason] and [evidence] tables are copied verbatim from
  registries/close_policy.toml, so the fixtures exercise the live rules. The epoch, checks, override, refusal list and
  pre-lint rows are the fixtures' own.
- `{honest,planted}/<case>/`, one directory per case:
  - `issues.jsonl`: a `br`-style export. It holds the case's bead (a `BD-9nn` ref) and its blockers.
  - `tree/`: the files of the case's first commit.
  - `later/`, when present: the files of a second commit on top of the first.
  - `reverify.jsonl`, when present: pre-lint re-verification rows.
  The tests build a git repository from `tree/` and `later/` in a scratch directory. A fixture holds no `.git`.
- `cases.json`: for each case its directory, bead, expected exit, findings (rule key and subcase), diagnostics and
  gate-bearing rows. Each planted case is built to raise exactly its own finding.
- `rgr_08_rule.json`: the recorded §64.5 G-VV-RGR-08 rule (close-reason arm) and §60.9 601 `close_reason_malformed` row,
  quoted from the plan with their BLAKE3. It also holds verdicts on every fixture reason plus edge reasons, computed
  here with Python's `re` over the plan's own regex. bd_022's `shared_rules_with_rgr` holds the lint to those verdicts
  until BD-325.2's RGR lane exists.
"""

import json
import os
import re
import subprocess
import sys
import tomllib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
POLICY = os.path.join(ROOT, "registries", "close_policy.toml")

EPOCH = "2026-06-01T00:00:00Z"
RECEIPT_UTC = "2026-07-01T09:00:00.000000Z"
CLOSED_AT = "2026-07-01T09:00:05.000000Z"
PRE_CLOSED_AT = "2026-05-01T12:00:00.000000Z"
RECEIPT_SCHEMA = "forl.close_receipt.v1"
LEDGER_SCHEMA = "forl.close_receipt_ledger.v1"
REVERIFY_SCHEMA = "forl.pre_lint_reverify.v1"
NO_HEAD = "0" * 40  # a fixture receipt's `head`: the lint does not read it; a real receipt carries the HEAD commit


def b3(data: bytes) -> str:
    return subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout.decode().strip()


def canonical(obj) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


def test_record(target, crate="xtask", passed=3, failed=0, secs="0.12"):
    """A captured `cargo test` output, headed by the command that produced it (policy test_record_header)."""
    status = "ok" if failed == 0 else "FAILED"
    lines = [f"# command: cargo test -p {crate} --test {target}",
             f"    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.05s",
             f"     Running tests/{target}.rs (target/debug/deps/{target}-0000000000000000)",
             "", f"running {passed + failed} tests"]
    lines += [f"test case_{k} ... ok" for k in range(passed)]
    lines += [f"test case_failing_{k} ... FAILED" for k in range(failed)]
    lines += ["", f"test result: {status}. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out; "
                  f"finished in {secs}s", ""]
    return "\n".join(lines).encode()


class Case:
    def __init__(self, name, kind, bead, doc, exit_code, findings=(), diagnostics=(), gate_bearing=0):
        self.name, self.kind, self.bead, self.doc = name, kind, bead, doc
        self.issue = "fx-" + bead.lower().replace("-", "")
        self.exit, self.findings, self.diagnostics, self.gate_bearing = exit_code, list(findings), list(diagnostics), gate_bearing
        self.tree = {"README.md": f"BD-022 fixture case {name}: {doc}\n".encode()}
        self.later = {}
        self.issues = []
        self.reverify = []
        self.reason = None

    # ---- building blocks ------------------------------------------------------------------------------------------
    def record_path(self, file="test_output.txt"):
        return f"evidence/{self.bead}/{file}"

    def put(self, path, data, later=False):
        (self.later if later else self.tree)[path] = data
        return b3(data)

    def test_target(self, target, crate_dir="xtask"):
        self.tree[f"{crate_dir}/tests/{target}.rs"] = (
            b"//! BD-022 fixture test target: the lint checks that it exists at the close commit; it never runs it.\n")

    def receipt(self, blockers=(), utc=RECEIPT_UTC, later=False, ledger=True, tamper_ledger=False):
        """The close-time receipt (scripts/beads/close_receipt.py's format) and its ledger row; returns its BLAKE3."""
        rows = [{"issue": b, "bead": bead, "status": at_close} for b, bead, at_close, _ in blockers]
        body = {"schema": RECEIPT_SCHEMA, "bead": self.bead, "issue": self.issue, "utc": utc, "head": NO_HEAD,
                "blockers": sorted(rows, key=lambda r: r["issue"]),
                "all_blockers_closed": all(r["status"] == "closed" for r in rows)}
        data = (json.dumps(body, sort_keys=True, indent=1, ensure_ascii=False) + "\n").encode()
        path = f"evidence/{self.bead}/close_receipt.json"
        digest = self.put(path, data, later)
        if ledger:
            row = {"schema": LEDGER_SCHEMA, "seq": 0, "bead": self.bead, "issue": self.issue, "receipt": path,
                   "receipt_blake3": digest, "utc": utc, "prev": "genesis"}
            row["row_blake3"] = b3(canonical(row))
            if tamper_ledger:
                row["prev"] = b3(b"a row that never existed")
            self.put("evidence/close_receipts.jsonl", (json.dumps(row, sort_keys=True) + "\n").encode(), later)
        return digest

    def close(self, reason, labels=(), blockers=(), closed_at=CLOSED_AT, extra_issues=()):
        """The case's closed issue plus one issue per blocker, in its current status."""
        self.reason = reason
        deps = [{"issue_id": self.issue, "depends_on_id": b, "type": "blocks", "created_at": "2026-06-15T00:00:00Z",
                 "created_by": "fixture", "metadata": "{}", "thread_id": ""} for b, _, _, _ in blockers]
        self.issues.append({"id": self.issue, "title": f"{self.bead} fixture: {self.name}", "status": "closed",
                            "priority": 1, "issue_type": "task", "external_ref": self.bead, "closed_at": closed_at,
                            "close_reason": reason, "labels": sorted(labels), "dependencies": deps})
        for b, bead, _, now in blockers:
            row = {"id": b, "title": f"{bead} fixture blocker", "status": now, "priority": 1, "issue_type": "task",
                   "external_ref": bead, "labels": [], "dependencies": []}
            if now == "closed":
                row["closed_at"] = "2026-06-20T00:00:00.000000Z"
                row["close_reason"] = f"Fixture blocker of {self.bead}; outside the case's --bead scope"
            self.issues.append(row)
        self.issues.extend(extra_issues)
        # context: a real export holds unrelated open and in-progress issues, which the lint must ignore
        n = self.bead[3:]
        self.issues.append({"id": f"fx-ctx{n}-epic", "title": f"Fixture epic around {self.bead}", "status": "open",
                            "priority": 2, "issue_type": "epic", "labels": ["phase:WK0"], "dependencies": []})
        self.issues.append({"id": f"fx-ctx{n}-wip", "title": f"Fixture work in progress beside {self.bead}",
                            "status": "in_progress", "priority": 2, "issue_type": "task", "external_ref": f"BD-7{n[1:]}",
                            "labels": ["crate:xtask"], "dependencies": [
                                {"issue_id": f"fx-ctx{n}-wip", "depends_on_id": self.issue, "type": "blocks",
                                 "created_at": "2026-06-15T00:00:00Z", "created_by": "fixture", "metadata": "{}",
                                 "thread_id": ""}]})

    def rust_close(self, *, target=None, crate="xtask", crate_dir=None, labels=("crate:xtask",), blockers=(),
                   outcome=None, header_target=None, failed=0, extra="", cite_digest=None, receipt=True,
                   receipt_utc=RECEIPT_UTC, tamper_ledger=False, cite_receipt=None, test_file=True, record=True):
        target = target or self.bead.lower().replace("-", "_").replace(".", "_")
        crate_dir = crate_dir or crate
        if test_file:
            self.test_target(target, crate_dir)
        digest = self.put(self.record_path(), test_record(header_target or target, crate, failed=failed)) if record \
            else b3(b"never committed")
        rd = self.receipt(blockers, utc=receipt_utc, tamper_ledger=tamper_ledger) if receipt else b3(b"no receipt")
        parts = [f"{self.doc};", f"record:{self.record_path()}", f"test:{crate}/{target}",
                 f"blake3:{cite_digest or digest}", f"receipt:blake3:{cite_receipt or rd}"]
        if outcome:
            parts.append(f"outcome:{outcome}")
        if extra:
            parts.append(extra)
        self.close(" ".join(parts), labels, blockers)

    def check_close(self, check, record_obj, labels, blockers=()):
        digest = self.put(self.record_path("check_output.json"),
                          (json.dumps(record_obj, sort_keys=True, indent=1) + "\n").encode())
        rd = self.receipt(blockers)
        self.close(f"{self.doc}; record:{self.record_path('check_output.json')} check:{check} blake3:{digest} "
                   f"receipt:blake3:{rd}", labels, blockers)

    def pre_lint_close(self, verdict=None, cite_prefix=True):
        """A close before the epoch: its record in the tree and (with `verdict`) a re-verification row."""
        rec = {"check": "fixture standalone check", "exit": 0, "problems": [], "utc": "2026-05-01T11:59:00Z"}
        data = (json.dumps(rec, sort_keys=True, indent=1) + "\n").encode()
        digest = self.put(self.record_path("check_output.json"), data)
        reason = f"{self.doc}; standalone check record {self.record_path('check_output.json')}"
        if cite_prefix:
            reason += f" (BLAKE3 {digest[:16]})"
        self.close(reason, labels=(), closed_at=PRE_CLOSED_AT)
        if verdict:
            norm = b3(b"normalised record")
            self.reverify.append({"schema": REVERIFY_SCHEMA, "bead": self.bead, "record": self.record_path("check_output.json"),
                                  "recorded_blake3": digest, "recorded_norm_blake3": norm,
                                  "reproduced_norm_blake3": norm if verdict == "reproduced" else b3(b"another output"),
                                  "verdict": verdict, "exits": [0], "rows": None, "volatile": [],
                                  "record_commit": NO_HEAD, "host_scope": "fixture", "utc": "2026-06-01T00:00:00Z",
                                  "detail": "the re-run reproduces the committed record" if verdict == "reproduced"
                                  else "the re-run differs from the committed record"})


def closed_blocker(n):
    return (f"fx-b{n}", f"BD-8{n % 100:02d}", "closed", "closed")


def cases():
    out = []

    def case(*a, **k):
        c = Case(*a, **k)
        out.append(c)
        return c

    # ---------------------------------------------------------------- honest -------------------------------------
    c = case("honest_close", "honest", "BD-901", "Implemented the fixture frobnicator end to end", 0)
    c.rust_close(blockers=[closed_blocker(901)])

    c = case("close_then_blocker_reopened_honest", "honest", "BD-902",
             "Closed with its blocker closed; the blocker was reopened later", 0,
             diagnostics=["blocker_reopened_after_close"])
    c.rust_close(blockers=[("fx-b902", "BD-802", "closed", "open")])

    c = case("archive_route_honest", "honest", "BD-903", "WK0 fixture capture verified by its manifest check", 0)
    c.check_close("archive-manifest", {"check": "archive manifest evidence check", "exit": 0, "problems": []},
                  labels=["exempt:archive"])

    c = case("human_route_honest", "honest", "BD-904", "Reviewer adjudication of the fixture draft", 0)
    c.check_close("human-record", {"check": "human record", "role": "reviewer", "utc": "2026-06-30T16:00:00Z",
                                   "artefact_digest": b3(b"the fixture draft under review\n")}, labels=["log:human"])

    c = case("refusal_specified_honest", "honest", "BD-905",
             "The specified typed refusal is raised on the fixture's missing input", 0)
    c.rust_close(outcome="refusal")

    c = case("pre_lint_close_reverified", "honest", "BD-906", "Day-one fixture capture checked by its standalone check", 0)
    c.pre_lint_close(verdict="reproduced")

    c = case("gate_bearing_close_listed_apart", "honest", "BD-907",
             "Implemented the fixture gate harness; the close is not a gate pass", 0, gate_bearing=1)
    c.rust_close(labels=("crate:xtask", "gate:G-FIXTURE-01"))

    # (not named target_*: rch's transfer excludes directories matching `target_*/`)
    c = case("override_target_honest", "honest", "BD-908",
             "Implemented the fixture subcommand; its acceptance cell names its own target", 0)
    c.rust_close(target="close_reasons_cli")

    c = case("not_triggered_conditional_honest", "honest", "BD-909",
             "The fixture trigger did not fire; its producer's check is recorded", 0)
    c.rust_close(outcome="not-triggered", labels=("crate:xtask", "conditional:fixture-trigger"))

    # ---------------------------------------------------------------- planted ------------------------------------
    c = case("generic_done_planted", "planted", "BD-921", "bulk close", 8, [("generic_reason", "generic_word")])
    c.close("done")

    c = case("short_reason_planted", "planted", "BD-922", "19 characters", 8, [("generic_reason", "too_short")])
    c.close("test:xtask/bd_922 a")

    c = case("no_prefix_planted", "planted", "BD-923", "no typed reference", 8, [("generic_reason", "no_reference")])
    c.close("Implemented the close-reason lint end to end with tests")

    fake, fake_r = b3(b"cited output"), b3(b"cited receipt")
    c = case("missing_evidence_path_planted", "planted", "BD-924", "no record path", 8, [("evidence_missing", "path")])
    c.close(f"Built the fixture; test:xtask/bd_924 blake3:{fake} receipt:blake3:{fake_r}")

    c = case("missing_test_name_planted", "planted", "BD-925", "no test or check", 8, [("evidence_missing", "test")])
    c.close(f"Built the fixture; record:evidence/BD-925/test_output.txt blake3:{fake} receipt:blake3:{fake_r}")

    c = case("missing_digest_planted", "planted", "BD-926", "no output digest", 8, [("evidence_missing", "digest")])
    c.close(f"Built the fixture; record:evidence/BD-926/test_output.txt test:xtask/bd_926 receipt:blake3:{fake_r}")

    c = case("digest_from_other_command_planted", "planted", "BD-927",
             "Cites a record that another command produced", 8, [("digest_wrong_command", "record")])
    c.rust_close(header_target="bd_023")

    c = case("stale_digest_planted", "planted", "BD-928", "Cites the digest of a stale run at an earlier commit", 8,
             [("digest_mismatch", "record")])
    c.test_target("bd_928")
    stale = c.put(c.record_path(), test_record("bd_928", secs="0.12"))
    fresh = c.put(c.record_path(), test_record("bd_928", secs="0.31"), later=True)
    assert stale != fresh
    rd = c.receipt(later=True)
    c.close(f"{c.doc}; record:{c.record_path()} test:xtask/bd_928 blake3:{stale} receipt:blake3:{rd}", ["crate:xtask"])

    c = case("test_target_missing_planted", "planted", "BD-929", "Cites bd_929, which does not exist at the close commit",
             8, [("test_target_missing", "target")])
    c.rust_close(test_file=False)

    c = case("default_target_missing_planted", "planted", "BD-930",
             "Cites a test other than bd_930 with no registered override", 8, [("default_target_missing", "target")])
    c.rust_close(target="smoke_all")

    c = case("open_blocker_planted", "planted", "BD-931", "Closed while its blocker was open", 8,
             [("open_blocker", "blocker_open")])
    c.rust_close(blockers=[("fx-b931", "BD-831", "open", "open")])

    c = case("open_close_then_blocker_closed_planted", "planted", "BD-932",
             "Closed while its blocker was open; the blocker closed later", 8, [("open_blocker", "blocker_open")])
    c.rust_close(blockers=[("fx-b932", "BD-832", "open", "closed")])

    c = case("close_receipt_missing_planted", "planted", "BD-933", "Closed without a close-time receipt", 8,
             [("open_blocker", "close_receipt_missing")], diagnostics=["close_commit_from_record"])
    c.rust_close(receipt=False)

    c = case("close_receipt_mismatch_planted", "planted", "BD-950", "Cites a receipt digest that is not its receipt's", 8,
             [("open_blocker", "close_receipt_missing")])
    c.rust_close(cite_receipt=b3(b"some other receipt"))

    c = case("archive_route_unverified_planted", "planted", "BD-934", "Cites an archive check that is not registered", 8,
             [("route_unverified", "unregistered")])
    c.check_close("archive-nonexistent", {"check": "archive manifest evidence check", "exit": 0, "problems": []},
                  labels=["exempt:archive"])

    c = case("refusal_as_capability_planted", "planted", "BD-935",
             "A positive-capability bead closed on a refusal", 8, [("refusal_as_capability", "refusal")])
    c.rust_close(outcome="refusal")

    c = case("pre_lint_close_digest_drift_planted", "planted", "BD-936",
             "Day-one fixture capture whose check no longer reproduces", 8, [("pre_lint_digest_drift", "drift")])
    c.pre_lint_close(verdict="drift")

    c = case("not_triggered_unconditional_planted", "planted", "BD-937",
             "Closed not-triggered without a conditional label", 8,
             [("refusal_as_capability", "not_triggered_unconditional")])
    c.rust_close(outcome="not-triggered")

    c = case("person_named_planted", "planted", "BD-938", "Implemented the fixture frobnicator", 8,
             [("person_named", "reason")])
    c.rust_close(extra="reviewed by @fixture-maintainer")

    c = case("other_bead_path_planted", "planted", "BD-939", "Cites another bead's evidence path", 8,
             [("evidence_missing", "path_other_bead")])
    c.close(f"Built the fixture; record:evidence/BD-901/test_output.txt test:xtask/bd_939 blake3:{fake} "
            f"receipt:blake3:{fake_r}")

    c = case("human_route_unverified_planted", "planted", "BD-941", "A human record whose signer is not a registered role",
             8, [("route_unverified", "human_fields")])
    c.check_close("human-record", {"check": "human record", "role": "contractor", "utc": "2026-06-30T16:00:00Z",
                                   "artefact_digest": b3(b"the fixture draft under review\n")}, labels=["log:human"])

    c = case("ledger_chain_broken_planted", "planted", "BD-942", "Implemented the fixture frobnicator", 8,
             [("ledger_chain_broken", "row")])
    c.rust_close(tamper_ledger=True)

    c = case("check_not_passing_planted", "planted", "BD-943", "An archive check record that shows a failure", 8,
             [("check_not_passing", "record")])
    c.check_close("archive-manifest", {"check": "archive manifest evidence check", "exit": 8,
                                       "problems": [{"code": 505, "detail": "digest mismatch"}]}, labels=["exempt:archive"])

    c = case("test_not_passing_planted", "planted", "BD-944", "A test record that shows a failing test", 8,
             [("test_not_passing", "record")])
    c.rust_close(failed=1)

    c = case("pre_lint_unregistered_planted", "planted", "BD-945", "A pre-lint close with no re-verification row in the policy",
             8, [("pre_lint_unregistered", "row")])
    c.pre_lint_close()

    c = case("receipt_after_close_planted", "planted", "BD-946", "A receipt written after the close", 8,
             [("open_blocker", "receipt_after_close")])
    c.rust_close(receipt_utc="2026-07-01T09:00:09.000000Z")

    c = case("evidence_unresolved_planted", "planted", "BD-947", "Cites a record that was never committed", 8,
             [("evidence_unresolved", "close_commit")])
    c.rust_close(record=False, receipt=False)

    c = case("pre_lint_unverified_planted", "planted", "BD-948",
             "A registered pre-lint close that was never re-verified", 8, [("pre_lint_unverified", "no_row")])
    c.pre_lint_close()

    c = case("crate_not_owner_planted", "planted", "BD-949", "Cites a test in a crate the bead does not own", 8,
             [("default_target_missing", "crate_not_owner")])
    c.rust_close(crate="forl-types", crate_dir="crates/forl-types")
    return out


def policy_text(cs):
    text = open(POLICY, encoding="utf-8").read()
    start, end = text.index("[reason]"), text.index("# Registered evidence checks")
    shared = text[start:end].rstrip() + "\n"
    pre = {c.bead for c in cs if c.issues and c.issues[0]["closed_at"] == PRE_CLOSED_AT and c.name != "pre_lint_unregistered_planted"}
    rows = "".join(f'\n[[pre_lint]]\nbead = "{b}"\nrecord = "evidence/{b}/check_output.json"\nexpect_exit = [0]\n'
                   f'commands = [["python3", "fixture_check.py", "--output", "{{out}}"]]\n' for b in sorted(pre))
    refusal = sorted(c.bead for c in cs if c.name == "refusal_specified_honest")
    return f"""# BD-022 fixture policy, written by tests/fixtures/bd_022/make_fixtures.py: do not edit by hand.
# [reason] and [evidence] are copied verbatim from registries/close_policy.toml (bd_022 `fixture_policy_shares_live_rules`
# holds them equal); the epoch, checks, override, refusal list and pre-lint rows below are the fixtures' own.
schema = "forl.close_policy.v1"
lint_epoch_utc = "{EPOCH}"
refusal_specified = {json.dumps(refusal)}

{shared}
[[check]]
name = "archive-manifest"
route = "archive"
record_check = "archive manifest evidence check"
labels = ["exempt:archive"]

[[check]]
name = "human-record"
route = "human"
record_check = "human record"
labels = ["log:human", "exempt:outreach"]

[[target_override]]
bead = "BD-908"
tests = ["xtask/close_reasons_cli"]
{rows}"""


def plan_row(path, startswith):
    for line in open(os.path.join(ROOT, path), encoding="utf-8"):
        if line.startswith(startswith):
            return line.rstrip("\n")
    sys.exit(f"make_fixtures: {path}: no row starting {startswith!r}")


def rgr_rule(cs, policy):
    """The §64.5 rule as the plan states it, and its verdicts by an independent (Python `re`) implementation."""
    row = plan_row("planning/plan_parts/13_partX.md", "| G-VV-RGR-08 |")
    row601 = plan_row("planning/plan_parts/12_partIX.md", "| `close_reason_malformed` |")
    cell = ""
    for name in sorted(os.listdir(os.path.join(ROOT, "planning", "plan_parts"))):
        if name.endswith(".md"):
            for line in open(os.path.join(ROOT, "planning", "plan_parts", name), encoding="utf-8"):
                if 'Rejects generic reasons ("done", "fixed", "works", "implemented")' in line and "BD-022" in line:
                    cell = line.rstrip("\n")
    if not cell:
        sys.exit("make_fixtures: the BD-022 acceptance row naming the generic reasons was not found in the plan")
    min_chars = int(re.search(r"≥ (\d+) characters", row).group(1))
    regex = re.search(r"regex `([^`]+)`", row).group(1).replace("\\|", "|")
    generic = re.findall(r'"([a-z]+)"', cell[cell.index("Rejects generic reasons"):].split(")")[0])
    filler = policy["reason"]["filler_words"]
    compiled = re.compile(regex)

    def verdict(reason):
        words = re.findall(r"[^\W_]+", reason.lower())
        if words and all(w in generic or w in filler for w in words) and any(w in generic for w in words):
            return "generic_word"
        if len(reason) < min_chars:
            return "too_short"
        if not compiled.search(reason):
            return "no_reference"
        return None

    def triple(reason, bead):
        toks = reason.split()
        has_path = any(re.fullmatch(rf"[(\[\"']*record:evidence/{re.escape(bead)}/\S+", t) for t in toks)
        has_test = any(re.search(r"(^|[(\[\"'])(test:[^/\s]+/\S+|check:\S+)", t) for t in toks)
        has_digest = any(re.search(r"(^|[(\[\"'])blake3:[0-9a-f]{64}\b", t) for t in toks)
        return has_path and has_test and has_digest

    reasons = []
    for c in cs:
        if c.reason is not None and c.issues[0]["closed_at"] != PRE_CLOSED_AT:
            form = verdict(c.reason)
            reasons.append({"case": c.name, "bead": c.bead, "reason": c.reason, "form": form,
                            "rgr_601": "fail" if form or not triple(c.reason, c.bead) else "pass"})
    edges = ["Done.", "  FIXED!!  ", "It is done", "works works works", "Implemented.", "implemented and done, ok",
             "TEST:xtask/bd_100 is upper case here", "the test: field is empty here ok", "xtest:foo is not at a word start",
             "_test:foo is not at a word start either", "re-test:foo starts after a hyphen", "étest:foo follows a letter",
             "(record:evidence/x) in parentheses, ok", "commit:abc", "decision:ADR-030 ruled on 2026-07-01",
             "ci:run-123 passed for the fixture", "see test:xtask/bd_1", "a b c d e f g h i j k l m n o p q r s t",
             "record:\tevidence/BD-100/x has a tab after the colon",
             # one non-filler word away from generic: a drift in the filler list flips these
             "done and tested", "fixed the parser"]
    return {"schema": "forl.bd022.rgr_rule.v1",
            "note": "The §64.5 G-VV-RGR-08 close-reason predicate and the §60.9 601 row, quoted from the plan, with "
                    "verdicts computed by Python `re` over the plan's own regex. bd_022 `shared_rules_with_rgr` holds the "
                    "lint to these verdicts until BD-325.2's RGR lane exists; regenerate with make_fixtures.py.",
            "sources": {"g_vv_rgr_08": {"path": "planning/plan_parts/13_partX.md", "row": row, "blake3": b3(row.encode())},
                        "rgr_601": {"path": "planning/plan_parts/12_partIX.md", "row": row601, "blake3": b3(row601.encode())},
                        "bd_022_acceptance": {"row": cell, "blake3": b3(cell.encode())}},
            "min_chars": min_chars, "reference_regex": regex, "generic_words": generic, "filler_words_from_policy": filler,
            "fixture_reasons": reasons,
            "edge_reasons": [{"reason": r, "form": verdict(r)} for r in edges]}


def write(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as fh:
        fh.write(data)


def main():
    cs = cases()
    with open(POLICY, "rb") as fh:
        policy = tomllib.load(fh)
    write(os.path.join(HERE, "policy.toml"), policy_text(cs).encode())
    index = []
    for c in cs:
        d = os.path.join(HERE, c.kind, c.name)
        for part, files in (("tree", c.tree), ("later", c.later)):
            for p, data in files.items():
                write(os.path.join(d, part, p), data)
        write(os.path.join(d, "issues.jsonl"), b"".join(canonical(i) + b"\n" for i in c.issues))
        if c.reverify:
            write(os.path.join(d, "reverify.jsonl"), b"".join(canonical(r) + b"\n" for r in c.reverify))
        index.append({"case": c.name, "kind": c.kind, "dir": f"{c.kind}/{c.name}", "bead": c.bead, "issue": c.issue,
                      "doc": c.doc, "expect_exit": c.exit, "findings": [list(f) for f in c.findings],
                      "diagnostics": c.diagnostics, "gate_bearing": c.gate_bearing, "later": bool(c.later),
                      "reverify": bool(c.reverify)})
    write(os.path.join(HERE, "cases.json"), (json.dumps({"schema": "forl.bd022.cases.v1", "cases": index}, indent=1,
                                                         ensure_ascii=False) + "\n").encode())
    write(os.path.join(HERE, "rgr_08_rule.json"),
          (json.dumps(rgr_rule(cs, policy), indent=1, ensure_ascii=False) + "\n").encode())
    print(f"make_fixtures: {len(cs)} cases ({sum(c.kind == 'honest' for c in cs)} honest, "
          f"{sum(c.kind == 'planted' for c in cs)} planted)", file=sys.stderr)


if __name__ == "__main__":
    main()
