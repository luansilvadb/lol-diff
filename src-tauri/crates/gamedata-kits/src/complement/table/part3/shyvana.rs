use gamedata::kit::BoostStat::{AttackRange, Health};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::{Target, Trigger};

use super::super::super::piece::{spreads, Fix, Gain, Num, Piece, Take};

use Num::{Of, Ratio, Said};

/// How long a full gauge lasts.
const DRAGON: Option<Num> = Some(Ratio("R", "100", "FuryDrainPerSecond"));

/// What a key does besides while she is a dragon.
const fn dragon(on: &'static [Trigger], hits: &'static [Take]) -> Piece {
    Piece::During { slot: R, seconds: DRAGON, on, hits, controls: &[], gains: &[], states: &[], cooldown_less: None }
}

pub const PIECES: &[Piece] = &[
    // Mostly from the jungle: a takedown is worth three of the many she brings.
    Piece::Counter {
        name: "Scalemail",
        stacks: Some("{bba88b2a}"),
        per: &[],
        max: None,
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::Fix(Fix::Explained("P", "boost Armor")),
    Piece::Fix(Fix::Explained("P", "boost MagicResist")),
    // Two slashes before the cooldown.
    Piece::Fix(Fix::Count("Q", "Calc_Damage", Said(2))),
    Piece::Fix(Fix::Crit("Q", "Calc_Damage")),
    Piece::Fix(Fix::Empowers("Q", Said(2), Some(Of("Q", "EnhanceDuration")))),
    // A hundred of fury opens it, and the dragon lasts while there is some left.
    Piece::Fix(Fix::FillsUp { at: "R", whole: "100", per_second: "FuryGain*2" }),
    Piece::Fix(Fix::Explained("R", "boost Health")),
    Piece::Fix(Fix::DropBoost("R", Health)),
    Piece::Transform {
        slot: Some(R),
        forms: &[],
        seconds: DRAGON,
        boosts_of: None,
        gains: &[
            Gain { at: "R", stat: Health, value: "Calc_Bonus_Health", less: None },
            Gain { at: "R", stat: AttackRange, value: "BonusAttackRange", less: None },
        ],
        attack_range: None,
    },
    // The bite after the two slashes.
    dragon(&[Cast(Q)], &[Take("Q", "Calc_Dragon_Form_Damage")]),
    dragon(&[Hit(W)], &[Take("W", "Calc_Base_Heal")]),
    // The fireball bursts on whom it hits, and burns the ground.
    dragon(&[Hit(E)], &[Take("E", "Calc_Dragon_Damage"), Take("E", "DamagePerSecond")]),
    Piece::Fix(Fix::ShieldLasts("W", Of("W", "Duration"))),
    // She flies there as she changes.
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Num::Reach("R")), blink: false }),
    // Both slashes hurt those around the target.
    spreads(&[Hit(Q)], Target::Area, &[Take("Q", "Calc_Damage")]),
];
