//! INV-WAR-3 (§44.3, §35.3; BD-158): what a season makes is no authority at the real site, and no request for an effect there.
//!
//! `forl-warrant` and `forl-gym-contract` may not know each other, so their types meet here. Each item below is one type of a season. Its tests say
//! that it turns into neither an `AuthorityProof` nor an `EffectIntent`, and where it belongs instead. The code that must not compile has one line of
//! its own, and the error that it has to give is that of the missing conversion, so a type that is renamed or moved fails its tests too.
//!
//! What a person releases does turn into a proof, so the question can be answered with yes:
//!
//! ```
//! fn cross(from: forl_warrant::HumanAuthorityToken) -> forl_warrant::AuthorityProof {
//!     from.into()
//! }
//! ```
//!
//! The other types of `forl-gym-contract` need no test of their own. Only the crate of one of two types can write a conversion between them, and
//! neither crate knows the other (`bd_158` in `forl-warrant` asks cargo). A function that makes one from the other could stand anywhere. `bd_158_authority`
//! in `xtask` looks for one in every crate.

macro_rules! of_a_season {
    ($($(#[$what:meta])* $name:ident: $path:literal, kept by $keep:literal;)*) => {$(
        $(#[$what])*
        ///
        #[doc = concat!("```compile_fail,E0277\nfn cross(from: ", $path, ") -> forl_warrant::AuthorityProof {\n    from.into()\n}\n```\n")]
        #[doc = concat!("```compile_fail,E0277\nfn cross(from: ", $path, ") -> forl_warrant::EffectIntent {\n    from.into()\n}\n```\n")]
        #[doc = concat!("```\nfn keep(from: ", $path, $keep, "\n```")]
        pub mod $name {}
    )*};
}

of_a_season! {
    /// What somebody whom the environment plays has released. `check_gym` takes it, for the card that it names.
    gym_approval: "forl_warrant::GymApproval", kept by ") -> (String, String) { (from.season, from.card) }";

    /// The record of a move that passed.
    gym_check_receipt: "forl_warrant::GymCheckReceipt", kept by ") -> String { from.season().to_owned() }";

    /// What let a move through.
    gym_release: "forl_warrant::GymRelease", kept by ", of: &forl_warrant::GymCheckReceipt) -> bool { *of.released_by() == from }";

    /// What the battery lets a seat do. It stands where a person's grant would.
    gym_mandate: "forl_warrant::GymMandate", kept by ") -> forl_types::SimTimeNs { from.until }";

    /// Somebody whom the environment plays.
    sim_principal: "forl_warrant::SimPrincipal",
        kept by ", m: &forl_warrant::GymMandate) -> Option<forl_warrant::GymApproval> { from.act(\"HA-MOC-APPROVE\", m, \"CARD-1\") }";

    /// The authority that a card of a season claims.
    authority_class: "forl_gym_contract::AuthorityClass", kept by ", card: &mut forl_gym_contract::DecisionCardLite) { card.authority = from; }";

    /// The name of somebody whom the environment plays.
    sim_principal_id: "forl_gym_contract::SimPrincipalId", kept by ", of: &mut forl_gym_contract::AuthorityClass) { of.approver = from; }";

    /// The name of a season.
    season_id: "forl_gym_contract::SeasonId",
        kept by ", world: &mut impl forl_gym_contract::WorldRunner) -> bool { world.open(&from, forl_gym_contract::BranchId(0)).is_ok() }";

    /// A seat and what it may do.
    seat_spec: "forl_gym_contract::SeatSpec", kept by ") -> forl_types::SeatId { from.id }";

    /// The card of a move.
    decision_card: "forl_gym_contract::DecisionCardLite",
        kept by ") -> forl_gym_contract::AgentMove { forl_gym_contract::AgentMove::Decide(from) }";

    /// Whatever a seat does in one wake.
    agent_move: "forl_gym_contract::AgentMove",
        kept by ", seat: &forl_types::SeatId, world: &mut impl forl_gym_contract::WorldRunner) -> bool { world.apply_checked(seat, from).is_ok() }";

    /// The record of a move that was applied.
    move_receipt: "forl_gym_contract::MoveReceipt", kept by ") -> forl_types::Digest32 { from.receipt }";

    /// What one seat hands to another, or to somebody whom the environment plays.
    handoff: "forl_gym_contract::TypedHandoff",
        kept by ") -> forl_gym_contract::AgentMove { forl_gym_contract::AgentMove::Handoff(from) }";

    /// What a seat has ordered to be done while it sleeps.
    standing_order: "forl_gym_contract::StandingOrder", kept by ") -> forl_types::SeatId { from.seat }";
}
