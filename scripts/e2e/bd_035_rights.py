"""The questions of scripts/e2e/bd_035_rights.sh: PROGRAM OUT TRIPLE, from the repository's root.

PROGRAM is the built example `rights_cases` of forl-src. Every question is a process of its own, and each has to end with
the exit code and the refusal that the plan gives it. Writes OUT/e2e.jsonl, one line per question, and OUT/refusal.jsonl,
one line per refusal; exits with the number of the first step that failed, or 0.
"""
import json
import pathlib
import subprocess
import sys
import time

PROGRAM, OUT, TRIPLE = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
LIVE, CASES = "registries", "tests/fixtures/bd_035/"
# A federal row, one for internal calibration only, one for reference only, and one whose terms nobody has verified.
FEDERAL, INTERNAL, REFERENCE, UNKNOWN = "SRC:EIA-01", "SRC:CA-28", "SRC:ASY-04", "SRC:ST-01"
NOBODY = "SRC:EIA-99"
MISSING, NOT_GRANTED, REJECTED = "use_grant_missing", "use_action_not_granted", "registry_load_rejected"
TIERS = {"TierA": 142, "TierBAttribution": 5, "TierBShareAlike": 1, "TierCInternalCalibrationOnly": 88, "ReferenceOnlyNoDerivedFit": 1,
         "none": 5}
ACTS = ("Fetch", "Retain", "Analyze", "Fit", "RedistributeRaw", "RedistributeDerived")


def use(who, act, basis, source, page="same"):
    return ["use", who, act, basis, page, LIVE, source]


# Step, what is asked, the words, and the refusal that has to come: code, exit and subcase. None is an answer.
QUESTIONS = [
    (1, "the register of sources", ["catalogue", LIVE], None),
    (3, "a pack of a source for internal calibration", ["derive", "pack", LIVE, INTERNAL], (508, 7, "")),
    (3, "the same mixed with a federal source", ["derive", "pack", LIVE, FEDERAL, INTERNAL], (508, 7, "")),
    (3, "redistributing what is derived from it", ["derive", "redistribute", LIVE, INTERNAL], (509, 7, "")),
    (3, "a fit on a source for reference only", ["derive", "fit", LIVE, REFERENCE], (509, 7, "")),
    (3, "a release that the guard refuses", ["publish", "refuse", LIVE, FEDERAL], (513, 7, "")),
    (3, "a release of a source whose terms nobody has verified", ["publish", "pass", LIVE, UNKNOWN], (508, 7, "")),
    (3, "a fetch of a source without a row", use("analysis-tenant", "Fetch", "law", NOBODY), (508, 7, "")),
    (3, "an act by a terms page that has changed", use("analysis-tenant", "Analyze", "terms", FEDERAL, "changed"), (514, 7, "")),
    (3, "a second row for WK0-09", ["archive", CASES + "archive_duplicate_wk0_09"], (902, 5, REJECTED)),
    (3, "a file in a part that is not listed", ["archive", CASES + "archive_unlisted_part"], (902, 5, REJECTED)),
    (3, "a status that disagrees with its parts", ["archive", CASES + "archive_status_disagrees"], (902, 5, REJECTED)),
    (3, "another tenant's analysis of an unverified source", use("analysis-tenant", "Analyze", "none", UNKNOWN), (508, 7, MISSING)),
    (3, "another tenant's fit on it", use("fit-tenant", "Fit", "none", UNKNOWN), (508, 7, MISSING)),
    (3, "the reviewer's own analysis of it", use("rights-review", "Analyze", "none", UNKNOWN), (508, 7, NOT_GRANTED)),
    (3, "the reviewer's own fit on it", use("rights-review", "Fit", "none", UNKNOWN), (508, 7, NOT_GRANTED)),
    (3, "an analysis of it by a grant that somebody wrote", use("analysis-tenant", "Analyze", "terms", UNKNOWN), (508, 7, MISSING)),
    (3, "a fetch of it by a grant that somebody wrote", use("analysis-tenant", "Fetch", "law", UNKNOWN), (508, 7, MISSING)),
    (3, "a tenant who borrows another's grant", use("fit-tenant", "Analyze", "terms", FEDERAL), (508, 7, MISSING)),
    (3, "WK0-05 with its two parts", ["archive", CASES + "archive_wk0_05_partial"], None),
    (4, "a pack of a federal source", ["derive", "pack", LIVE, FEDERAL], None),
    (4, "a release of it that the guard passes", ["publish", "pass", LIVE, FEDERAL], None),
    *((4, f"{act} of a federal source, which its law allows everybody", use("analysis-tenant", act, "law", FEDERAL), None) for act in ACTS),
    (4, "an act by a terms page that reads as before", use("analysis-tenant", "Analyze", "terms", FEDERAL), None),
    (4, "the reviewer's fetch of an unverified source", use("rights-review", "Fetch", "none", UNKNOWN), None),
    (4, "the reviewer retains it", use("rights-review", "Retain", "none", UNKNOWN), None),
    (4, "ten honest rows of the archive", ["archive", CASES + "archive_honest"], None),
    (4, "the archive's own register", ["archive", LIVE], None),
]


def wrong_in(asked, answer):
    """What an answer says that it should not."""
    if asked == "the register of sources":
        wanted = {"rows": 242, "tiers": TIERS, "terms_unverified": 72, "classifier": "D10-v2"}
        return [name for name, value in wanted.items() if answer.get(name) != value]
    if asked == "WK0-05 with its two parts":
        row = answer["snapshots"].get("WK0-05", {})
        return [] if len(row.get("parts", [])) == 2 and row["status"].startswith("Partial") else [row]
    if asked == "ten honest rows of the archive":
        return [] if len(answer["snapshots"]) == 10 else [len(answer["snapshots"])]
    return []


rows, refusals, failed = [], [], 0
for step, asked, words, wanted in QUESTIONS:
    began = time.time()
    done = subprocess.run([PROGRAM, *words], capture_output=True, text=True, stdin=subprocess.DEVNULL)
    answer = json.loads(done.stdout) if done.stdout.strip() else {}
    if wanted is None:
        wrong = [f"exit {done.returncode}: {done.stderr.strip()}"] if done.returncode else wrong_in(asked, answer)
    else:
        code, exit_code, subcase = wanted
        said = (answer.get("refused"), answer.get("exit"), answer.get("subcase"), done.returncode)
        wrong = [] if said == (code, exit_code, subcase, exit_code) else [f"said {said}: {done.stderr.strip()}"]
        refusals.append({"bead": "BD-035", "step": step, "trigger": asked, "asked": words, **answer})
    rows.append({"bead": "BD-035", "test": "bd_035_rights", "step": step, "asked": asked, "words": words, "host": TRIPLE, "scope": "native",
                 "ts_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(began)), "exit": done.returncode, "refused": answer.get("refused"),
                 "subcase": answer.get("subcase"), "answer": answer if wanted is None else None, "wrong": wrong,
                 "seconds": round(time.time() - began, 3)})
    if wrong:
        failed = failed or step
        print(f"bd_035_rights: step {step}, {asked}: {wrong}", file=sys.stderr)
for name, lines in (("e2e.jsonl", rows), ("refusal.jsonl", refusals)):
    (OUT / name).write_text("".join(json.dumps(line) + "\n" for line in lines), encoding="utf-8")
print(f"{len(rows)} questions, {len(refusals)} of them refused, {sum(bool(row['wrong']) for row in rows)} answered wrongly")
sys.exit(failed)
