//! Values and damage for the property tests and the fuzzers, from a fixed seed.

use crate::samples::{budget, checked, d, eligibility, gate_run, receipt, request};
use forl_types::{Digest32, LaneTag, RowStatus, UtcInstant, WorkUnits, refusal_catalogue};
use forl_wire::*;

/// SplitMix64: the same numbers on every machine.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).expect("small")).expect("small")
    }

    fn yes(&mut self) -> bool {
        self.next() & 1 == 1
    }

    fn digest(&mut self) -> Digest32 {
        d(&self.next().to_string())
    }

    fn text(&mut self) -> String {
        const LETTERS: [char; 8] = ['a', 'Z', '0', ' ', '-', 'é', '油', '\t'];
        let body: String = (0..self.below(12))
            .map(|_| LETTERS[self.below(LETTERS.len())])
            .collect();
        format!("x{body}")
    }

    fn budget(&mut self) -> JobBudgetDecl {
        JobBudgetDecl {
            cores: (self.next() as u16).max(1),
            mem_bytes: self.next().max(1),
            wall_ns: self.next().max(1),
            work: WorkUnits(self.next()),
            poll_quota: self.next() as u32,
            priority: self.next() as u8,
            retries: RetryPolicyDecl {
                max_attempts: (self.next() as u32).max(1),
            },
            scratch: ScratchQuotaDecl {
                build_ssd_bytes: self.next(),
                big_scratch_bytes: self.next(),
            },
        }
    }

    pub fn request(&mut self) -> WorkRequest {
        WorkRequest {
            worker_generation: self.next(),
            stack_lock: self.digest(),
            budget: self.budget(),
            operation: self.text(),
            inputs: (0..self.below(5))
                .map(|_| (self.text(), self.digest()))
                .collect(),
            ..request()
        }
    }

    pub fn receipt(&mut self) -> ReproducibilityReceipt {
        const LANES: [LaneTag; 4] = [
            LaneTag::PublicObserved,
            LaneTag::ArchetypeSimulated,
            LaneTag::SyntheticTruth,
            LaneTag::PilotObserved,
        ];
        let mut out = receipt();
        if self.yes() {
            out.lane = Some(LANES[self.below(4)]);
            for _ in 0..self.below(4) {
                let mut member = eligibility(&self.text());
                member.provenance = LANES[self.below(4)];
                member.destination = self.text();
                out.gate_eligible.insert(member);
            }
        }
        for _ in 0..self.below(4) {
            let arm = self.yes().then(|| self.text());
            let mut run = gate_run(arm.as_deref(), None);
            run.gate = self.text();
            run.started = UtcInstant((self.next() >> 1) as i64);
            run.finished = self.yes().then_some(UtcInstant(i64::MAX));
            run.inputs = (0..self.below(4)).map(|_| self.digest()).collect();
            out.gate_runs.insert(run);
        }
        out.target_triple = self.text();
        out.calendars = self.digest();
        out.scope = self.yes().then(|| self.digest());
        out.fa_bundle = self.yes().then(|| self.digest());
        out.run.artifacts = (0..self.below(6))
            .map(|_| (self.text(), self.digest()))
            .collect();
        out.run.job_budget = if self.yes() { self.budget() } else { budget() };
        out
    }

    pub fn outcome(&mut self) -> QualifiedOutcome {
        match self.below(4) {
            0 => {
                let mut reply = checked(OutcomeSummary::Completed {
                    output_digest: self.digest(),
                });
                reply.receipt = self.receipt();
                reply.outcome = OutcomeSummary::Completed {
                    output_digest: reply.receipt.output,
                };
                QualifiedOutcome::completed(reply).expect("a success")
            }
            1 => QualifiedOutcome::Cancelled {
                resumable_checkpoint: self.yes().then(|| self.digest()),
            },
            2 => {
                let rows: Vec<_> = refusal_catalogue()
                    .expect("the catalogue")
                    .rows()
                    .filter(|row| row.status == RowStatus::Active)
                    .collect();
                let row = rows[self.below(rows.len())];
                let subcase = self.below(row.subcases.len() + 1);
                QualifiedOutcome::Refused {
                    code: row.code,
                    subcase: row.subcases.get(subcase).map(|known| known.key.to_owned()),
                    detail: self.text(),
                }
            }
            _ => QualifiedOutcome::Indeterminate { query: self.text() },
        }
    }

    /// One to three small changes: single bits and bytes, cuts, copies, and length bytes that keep a frame plausible.
    pub fn damage(&mut self, bytes: &[u8]) -> Vec<u8> {
        let mut out = bytes.to_vec();
        for _ in 0..=self.below(3) {
            if out.is_empty() {
                break;
            }
            let at = self.below(out.len());
            match self.below(7) {
                0 => out[at] ^= 1 << self.below(8),
                1 => out[at] = self.next() as u8,
                2 => out.truncate(at),
                3 => out.insert(at, self.next() as u8),
                4 => {
                    out.remove(at);
                }
                5 => out[at] = out[at].wrapping_add([1, 255][self.below(2)]),
                _ => {
                    let end = (at + 1 + self.below(40)).min(out.len());
                    let piece = out[at..end].to_vec();
                    let to = self.below(out.len());
                    out.splice(to..to, piece);
                }
            }
        }
        out
    }
}
