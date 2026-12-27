use gamedata::kit::BoostStat::DamageReduction;
use gamedata::kit::Refunded::Itself;
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::StateKind::Untargetable;
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Hit, Takedown};
use gamedata::kit::When::Always;

use super::super::super::piece::{spreads, Fix, Gain, Num, Piece, Take};

use Num::{Beyond, Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Crit("P", "TotalDamage")),
    Piece::Fix(Fix::OnHit("P", "TotalDamage")),
    Piece::EveryNth {
        counted: &[Attack],
        every: Of("P", "AttackCount"),
        hits: &[Take("P", "TotalDamage")],
        per_stack: &[],
        controls: &[],
    },
    // Alone with him, a target takes all four strikes: one whole and three weaker.
    Piece::Fix(Fix::Drop("Q", "SingleTotalDamage")),
    Piece::Fix(Fix::When("Q", "SubesquentDamage", Always)),
    Piece::Fix(Fix::Count("Q", "SubesquentDamage", Beyond("Q", "AlphaStrikeBounces"))),
    Piece::OnHitShare { slot: Q, take: Take("Q", "TotalDamage"), share: Of("Q", "BaseOnHitMultiplier"), times: None },
    Piece::OnHitShare {
        slot: Q,
        take: Take("Q", "SubesquentDamage"),
        share: Of("Q", "BaseOnHitMultiplier*SubsequentHitMultiplier"),
        times: Some(("Q", "AlphaStrikeBounces+-1")),
    },
    Piece::Fix(Fix::Explained("Q", "damage")),
    // Gone from the cast until the last strike.
    Piece::Fix(Fix::CastTime("Q", Hundredths(109))),
    Piece::Fix(Fix::StateFor("Q", Untargetable, Hundredths(109))),
    Piece::Fix(Fix::Refund { at: "Q", on: Attack, what: Itself, seconds: Some("BasicAttackCDR"), share: None }),
    // In a fight he taps it: the half second that takes the most off what hits him, one tick of the
    // heal and the attack back. The four seconds of the whole are for when nobody is near.
    Piece::Fix(Fix::CastTime("W", Of("W", "InitialExtraDRDuration"))),
    Piece::Fix(Fix::Over("W", "TotalHeal", Of("W", "InitialExtraDRDuration"))),
    Piece::Fix(Fix::Scale("W", "TotalHeal", Num::Ratio("W", "InitialExtraDRDuration", "HealDuration"))),
    Piece::Fix(Fix::ByMissingHealth {
        at: "W",
        value: "TotalHeal",
        target: false,
        most: Of("W", "MaxMissingHealthPercent"),
        full: Said(1),
    }),
    // What it holds, and what the start adds.
    Piece::Fix(Fix::DropBoost("W", DamageReduction)),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: DamageReduction, value: "DamageReduction*100", less: None },
        // It stays as long again after he stops.
        Some(Num::Multiple("W", "InitialExtraDRDuration", 2)),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "W", stat: DamageReduction, value: "InitialExtraDR*100", less: None },
        Some(Of("W", "InitialExtraDRDuration")),
    )),
    Piece::During {
        slot: E,
        seconds: Some(Of("E", "Duration")),
        on: &[Attack],
        hits: &[Take("E", "TotalDamage")],
        controls: &[],
        gains: &[],
        states: &[],
        cooldown_less: None,
    },
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    Piece::Extends { slot: R, on: &[Takedown], seconds: ("R", "RKillAssistExtension") },
    // The strikes take as long as he is gone.
    Piece::Fix(Fix::Over("Q", "TotalDamage", Hundredths(109))),
    Piece::Fix(Fix::Over("Q", "SubesquentDamage", Hundredths(109))),
    // With others near, each of them takes a whole strike.
    spreads(&[Hit(Q)], Target::Area, &[Take("Q", "TotalDamage")]),
];
