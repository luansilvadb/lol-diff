use gamedata::kit::BoostStat::{AbilityPower, DamageReduction, Health, MoveSpeed};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Stat;
use gamedata::kit::Trigger::Cast;
use gamedata::kit::When::{Always, IfCondition, PerExtra};

use super::super::super::piece::{every_nth, Fix, Gain, Num, Piece, Take};

use Num::{Inverse, Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Convert {
        at: "P",
        to: AbilityPower,
        from: Stat::Health,
        bonus: true,
        share: Inverse("P", "HPforAP"),
    }),
    Piece::Fix(Fix::Convert {
        at: "P",
        to: Health,
        from: Stat::AbilityPower,
        bonus: false,
        share: Of("P", "APRatioBonusHP"),
    }),
    // After two casts the next one also deals and heals this.
    Piece::Fix(Fix::OnlyMore { at: "Q", of: "EmpoweredDamageTooltip", over: "BaseDamageTooltip" }),
    every_nth(&[Cast(Q)], Said(3), &[Take("Q", "EmpoweredDamageTooltip"), Take("Q", "EmpoweredHealTooltip")]),
    // The uses that count toward it are kept however long ago.
    Piece::Fix(Fix::Banks("Q")),
    Piece::Fix(Fix::ConditionalBoost("Q", MoveSpeed)),
    Piece::Fix(Fix::AddSlow { at: "W", percent: "MoveSpeedMod*-100", seconds: Said(2) }),
    // In the pool he neither attacks nor casts.
    Piece::Fix(Fix::CastTime("W", Said(2))),
    Piece::Fix(Fix::NoCast(&["R"])),
    // Held to its strongest: he walks and may use the pool meanwhile, so the charge takes him no time.
    Piece::Fix(Fix::When("E", "MaxDamageTooltip", Always)),
    Piece::Fix(Fix::When("E", "MinDamageTooltip", IfCondition)),
    Piece::Fix(Fix::Certain("E", Slow)),
    // The infected take more from everybody, not only from him.
    Piece::Fix(Fix::DropBoosts("R")),
    Piece::Weaken {
        slot: R,
        seconds: Of("R", "Duration"),
        takes: &[Gain { at: "R", stat: DamageReduction, value: "DamageAmp", less: None }],
    },
    // Each champion past the first gives him a share of the heal once more.
    Piece::Fix(Fix::When("R", "SecondaryHealingTooltip", PerExtra)),
    // The plague does its damage when it is over; what it adds to all of his is there at once.
    Piece::Later {
        slot: R,
        seconds: Of("R", "Duration"),
        within: None,
        hits: &[Take("R", "Damage"), Take("R", "SecondaryHealingTooltip")],
        controls: &[],
    },
    // The pool hurts and heals for as long as he is in it.
    Piece::Fix(Fix::Over("W", "TotalDamage", Said(2))),
    Piece::Fix(Fix::Over("W", "TotalHeal", Said(2))),
];
