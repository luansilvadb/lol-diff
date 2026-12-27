use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::{KnockUp, Stun};
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{AbilityHit, Attack, Hit};
use gamedata::kit::{Refunded, Target};

use super::super::super::piece::{spreads, CritPart, Fix, Gain, Num, Piece, Take};

use Num::{Of, Past, Said};

pub const PIECES: &[Piece] = &[
    Piece::Waits {
        counted: &[AbilityHit],
        cooldown: ("P", "ShieldCooldown"),
        hits: &[Take("P", "TotalShield")],
        controls: &[],
    },
    // Nobody presses it: the third hit gives it all.
    Piece::Fix(Fix::DropBoosts("W")),
    Piece::Rhythm {
        counted: &[Attack, Hit(Q)],
        per_attack: None,
        every: Past("W", "StacksBeforeEffect"),
        wait: None,
        hits: &[Take("W", "TotalDamageTooltip")],
        controls: &[],
        gains: &[Gain { at: "W", stat: AttackSpeed, value: "AttackSpeed", less: None }],
        lasts: Some(Of("W", "SharedBuffsDuration")),
    },
    // Every third attack gives the whole of it: a third for each.
    Piece::Fix(Fix::Refund {
        at: "P",
        on: Attack,
        what: Refunded::Itself,
        seconds: Some("CDReductionOn3Hit*0.3333"),
        share: None,
    }),
    Piece::Fix(Fix::Explained("W", "refund ")),
    Piece::Fix(Fix::Lasts("R", KnockUp, Of("R", "RStunDuration"))),
    // Those pushed out of the way.
    Piece::Fix(Fix::Conditional("R", Stun)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E"])),
    // A critical strike adds only one attack damage's worth to it, not its base nor its ability power.
    Piece::Fix(Fix::CritSplit("E", "TotalDamageTooltip", CritPart::TotalAttack(1.0))),
    // The punch goes on to those behind the target.
    spreads(&[Hit(E)], Target::Cone, &[Take("E", "TotalDamageTooltip")]),
    // Whoever stands in her way is hurt as much, and stunned.
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Line,
        from: None,
        also: &[Take("R", "Damage")],
        only: &[],
        controls: &[("R", Stun)],
    },
    // Held to its most it goes this far: the record's growing range stops 10 short.
    Piece::Fix(Fix::ChargesTo("Q", Of("Q", "MinDashRange+ExtraDashRangeAtMaxCharge"))),
];
