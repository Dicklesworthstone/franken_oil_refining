//! §44.3 / §44.5 `Envelope` and EDR GA-19 `worst_case_bound(T_detect)` (C0 exact integer cents).

use crate::types::SevLevel;
use forl_types::WallId;
use std::collections::BTreeSet;

/// Human-owned authority envelope attached to a `DelegationGrant` (§44.3, §44.5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Envelope {
    /// Maximum loss permitted in one action (US dollar cents).
    pub per_action_cents: i128,
    /// Maximum cumulative loss permitted across one rolling window (US dollar cents).
    pub cumulative_cents: i128,
    /// Rolling cumulative window length in seconds.
    pub window_secs: u64,
    /// How long an error can go on before somebody notices (§44.5's `T_detect`), stated and signed with the grant. 0 is "not stated".
    pub detection_secs: u64,
    /// Counterparty allowlist; empty means no counterparty filter applied.
    pub counterparties: BTreeSet<String>,
    /// Observable-statistics regime gate (FE-15).
    pub regime_ok: bool,
    /// Active information walls enforced by this envelope (301).
    pub walls: BTreeSet<WallId>,
    /// EDR GA-19: irrevocable post-detection obligation overhang in cents.
    pub post_detection_obligation_cents: i128,
    /// EDR GA-19: realistic reversal cost after detection in cents.
    pub reversal_cost_cents: i128,
    /// EDR GA-19: liquidity / margin-call reserve in cents.
    pub margin_call_cents: i128,
    /// EDR GA-19: common-cause correlation multiplier in basis points (`10_000` = 1.0x, `>= 10_000`).
    pub correlation_bps: u64,
}

impl Envelope {
    /// Compute the largest loss (US dollar cents) caused by any admissible action prefix up to
    /// `t_detect_secs`, counting every consequence whenever it realizes (EDR GA-19):
    /// - bounded prefix exposure `min(cumulative_cents, per_action_cents * max_actions_in_t_detect)`
    ///   when `t_detect_secs` spans at most one window, scaling cleanly across windows;
    /// - irrevocable future obligations committed during the prefix;
    /// - realistic reversal cost after detection;
    /// - liquidity / margin calls;
    /// - common-cause correlation across positions sharing one cumulative limit (`correlation_bps`).
    pub fn worst_case_bound_cents(&self, t_detect_secs: u64, actions_per_window: u64) -> i128 {
        let per_action = self.per_action_cents.max(0);
        let cumulative = self.cumulative_cents.max(0);
        let windows = if self.window_secs == 0 || t_detect_secs == 0 {
            1u128
        } else {
            u128::from(t_detect_secs).div_ceil(u128::from(self.window_secs))
        };
        let per_window_cap = if actions_per_window == 0 {
            cumulative
        } else {
            let act_cap = per_action.saturating_mul(i128::from(actions_per_window));
            act_cap.min(cumulative)
        };
        let prefix_exposure =
            per_window_cap.saturating_mul(i128::try_from(windows).unwrap_or(i128::MAX));
        let corr_bps = i128::from(self.correlation_bps.max(10_000));
        // Ceiling division so rounding never understates worst-case loss.
        let correlated_prefix = prefix_exposure
            .saturating_mul(corr_bps)
            .saturating_add(9_999)
            / 10_000;
        correlated_prefix
            .saturating_add(self.post_detection_obligation_cents.max(0))
            .saturating_add(self.reversal_cost_cents.max(0))
            .saturating_add(self.margin_call_cents.max(0))
    }

    /// Classify the worst-case bound into §44.5 `SevLevel`.
    pub fn severity_at(&self, t_detect_secs: u64, actions_per_window: u64) -> SevLevel {
        SevLevel::from_worst_case_cents(
            self.worst_case_bound_cents(t_detect_secs, actions_per_window),
        )
    }

    /// The severity, in money, of everything this envelope admits until an error is noticed (§44.5). It assumes that every window is
    /// used up. An envelope without a detection time, or with an amount below zero, counts as SEV3.
    pub fn severity(&self) -> SevLevel {
        let amounts = [
            self.per_action_cents,
            self.cumulative_cents,
            self.post_detection_obligation_cents,
            self.reversal_cost_cents,
            self.margin_call_cents,
        ];
        if self.detection_secs == 0 || amounts.iter().any(|cents| *cents < 0) {
            SevLevel::Sev3
        } else {
            self.severity_at(self.detection_secs, 0)
        }
    }

    pub fn allows_counterparty(&self, counterparty: Option<&str>) -> bool {
        if self.counterparties.is_empty() {
            return true;
        }
        counterparty.is_some_and(|cp| self.counterparties.contains(cp))
    }
}
