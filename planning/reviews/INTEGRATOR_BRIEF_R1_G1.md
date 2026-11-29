# Round-1 integrator brief — group G1 (Parts 0, I, II, V)

You are integrating review revisions into the plan's part files, in place. Be meticulous. This is the planning-
workflow integration step: "integrate these revisions to the markdown plan in-place … at the end, tell me which
changes you wholeheartedly agree with, which you somewhat agree with, and which you disagree with."

## Hard rules

- Read the first 100 lines of `/Users/jemanuel/projects/AGENTS.md` first. **Never delete any file or directory.**
  Never touch `~/.local/share/coding-agent-search` or `/private/tmp/claude-501`. Signal no process you did not start.
- Edit **only**:
  - `planning/plan_parts/01_part0_partI.md` (Part 0, §1–§6);
  - `planning/plan_parts/02_partII.md` (§7–§12);
  - `planning/plan_parts/08_partV.md` (§34–§40).

  Backups exist in `planning/plan_parts/.bak_pre_dref/*.pre_R1`. Other agents are editing the other part files right
  now; do not touch them.
- Keep every heading exactly as it is (`# PART …`, `## <n>. <title>`); do not renumber sections. Keep the labels
  FACT / DESIGN / HYPOTHESIS / TARGET / OPEN / TOY / [U]. Never invent a citation. Do not drop features or depth.

## What to integrate

1. **Every proposal in `planning/reviews/R1_cc_1.md`** (28 proposals; 2 critical, 5 high) that targets files 01, 02
   or 08.
2. **From `planning/reviews/R1_agy_1.md`, the Part V portions only:**
   - R1-agy_1-24 (AgentMove application and multi-seat ordering);
   - R1-agy_1-30 (Ops-season milestone phase);
   - any other agy_1 proposal whose diff quotes `08_partV.md`, `01_part0_partI.md` or `02_partII.md`.

   You wrote these, so be strict with yourself: verify each one against the cited sections before applying it.
3. **Lead edits since the reviews were written.** "Docket" was renamed "Gazette" (ADR-027), and `G-SP-03`/`GATE-SP-03`
   became `G-SP-03a` where it meant the rate gate. When a `-` quote no longer matches exactly, match by meaning.

## Binding context

- **`planning/PLAN_SPINE.md`:** §3, §6 (ADR-018..028, OPEN-OWN-01..21) and §9 (FE-01..33). Reject a proposal that
  contradicts the spine unless it shows with evidence that the spine is wrong; mark that case "lead question".
- **Refusal codes:** Part IX §60.9 in `planning/plan_parts/12_partIX.md` (about lines 737–880) is canonical. Use its
  codes. If a proposal says a code is wrong in §60.9 itself (e.g. R1-cc_1-03 on 201/205), apply only the 01/02/08
  side and record the §60.9 change as a follow-up.
- **Gate IDs:** the gate register is Part X §66 in `13_partX.md`. Record register changes (e.g. R1-cc_1-02) as
  follow-ups.
- **Lead rulings so far:** `planning/plan_parts/LEAD_INTEGRATION_LOG.md`.
- **Verification:** check every factual claim a proposal makes about another part by grepping
  `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` (assembled; do not read it whole). Reviewers can be wrong.

## Multi-file proposals

Apply the 01/02/08 portion. For every other file, write a "Cross-part follow-up" entry giving:
- the target file;
- an exact quoted anchor line from that file as it is now;
- the replacement text;
- the proposal id.

## When done

1. Run `cd planning/plan_parts && python3 assemble.py --check-only`. It must report 72 sections with nothing missing
   or duplicated.
2. Write `planning/reviews/R1_G1_DISPOSITION.md`. It needs:
   - one row per proposal handled: id, severity, verdict (applied / partially applied / rejected / lead question /
     other part only), a one-line reason, and the sections touched;
   - the "Cross-part follow-ups" section;
   - the assemble check output;
   - three short lists: wholeheartedly agree, somewhat agree, disagree.
3. Print exactly: `PASS INTEGRATE DONE reviews/R1_G1_DISPOSITION.md`
