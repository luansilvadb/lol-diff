use gamedata::kit::BoostStat::AttackRange;
use gamedata::kit::ControlKind::{KnockBack, Stun};
use gamedata::kit::HitKind::Physical;
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Cast, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{holds_more, Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Reach};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackRange, value: "BonusPassiveRange", less: None })),
    Piece::Fix(Fix::Dash { at: "W", distance: None, blink: false }),
    // The passive burst needs a unit to die.
    Piece::Fix(Fix::When("E", "PassiveDamage", IfCondition)),
    Piece::Fix(Fix::AddPerStack("E", Physical, "ActiveDamage", Some("ActivePerStackAmp"))),
    Piece::Fix(Fix::Crit("E", "ActiveDamage")),
    // How many stacks the bomb takes before it goes off.
    Piece::Stored {
        counted: &[Attack, Hit(W), Hit(R)],
        release: None,
        max: Some(Of("E", "ActiveMaxStacks")),
        seconds: Some(Of("E", "ActiveDuration")),
        while_held: &[],
        first: &[],
        each: &[],
        at_max: None,
    },
    // A bomb with all of its stacks brings the jump back.
    Piece::Reset { applied: &[Cast(E)], reset: W, seconds: Of("E", "ActiveDuration") },
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Reach("W")), blink: false }),
    // As long as she takes to shoot.
    Piece::Fix(Fix::CastTime("E", Hundredths(23))),
    // It is aimed at one, and reaches those around as well.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Area)),
    // The bomb goes off with its fourth stack or when its time is over, not as it lands.
    Piece::Later {
        slot: E,
        seconds: Of("E", "ActiveDuration"),
        within: None,
        // Twice: what it does by itself, and what each stack adds to it.
        hits: &[Take("E", "ActiveDamage"), Take("E", "ActiveDamage")],
        controls: &[],
    },
    // The shell throws back whoever stands by the target.
    holds_more(&[Hit(R)], Target::Line, &[("R", KnockBack), ("R", Stun)]),
];
