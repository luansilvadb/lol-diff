use gamedata::kit::BoostStat::{AbilityPower, AttackDamage, AttackSpeed, HealingReceived};
use gamedata::kit::ControlKind::Slow;
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{Attack, Cast, Hit, Takedown};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Of, Said};

// All the stacks, which is when he detonates them.
const FULL: &str = "spell.VarusW:CDRPerBlightStack*300";

pub const PIECES: &[Piece] = &[
    // Of a champion's death, not of a minion's: once there is one, not from the start.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Boost(Gain { at: "P", stat: AttackSpeed, value: "ChampionAS", less: None }, None)),
    Piece::Fix(Fix::Boost(Gain { at: "P", stat: AttackDamage, value: "ChampionAD", less: None }, None)),
    Piece::Fix(Fix::Boost(Gain { at: "P", stat: AbilityPower, value: "ChampionAP", less: None }, None)),
    Piece::Fix(Fix::BoostLasts("P", AttackSpeed, Of("P", "ASDuration"))),
    Piece::Fix(Fix::BoostLasts("P", AttackDamage, Of("P", "ASDuration"))),
    Piece::Fix(Fix::BoostLasts("P", AbilityPower, Of("P", "ASDuration"))),
    Piece::Stacking {
        counted: &[Takedown],
        max: Said(1),
        // Each bonus has its own time, which grows with the level; this is the least of them.
        seconds: Said(5),
        boosts_of: Some("P"),
        gains: &[],
    },
    // The ground cuts healing while they stand on it; an ordinary enemy walks out about halfway.
    Piece::Weaken {
        slot: E,
        seconds: Of("E", "0.5*GroundDuration+GrievousDuration"),
        takes: &[Gain { at: "E", stat: HealingReceived, value: "GrievousAmount*100", less: None }],
    },
    // Attacks build the stacks an ability detonates; the chains leave three by themselves.
    Piece::Stored {
        counted: &[Attack, Hit(R), Hit(R), Hit(R)],
        release: Some(Q),
        max: Some(Of("W", "MaxStacks")),
        seconds: Some(Of("W", "DebuffDuration")),
        while_held: &[],
        first: &[Take("W", "PercentHPPerStack")],
        each: &[Take("W", "PercentHPPerStack")],
        at_max: None,
    },
    Piece::Fix(Fix::Explained("W", "refund ")),
    // "Damage and Blight detonation effects are increased by up to 70% based on charge time".
    Piece::Fix(Fix::ChargeAmplifies("Q", Of("Q", "MaxChannelAmp"))),
    Piece::Fix(Fix::RefundOfWhole { at: "Q", on: Hit(Q), share: FULL }),
    Piece::Fix(Fix::RefundOfWhole { at: "Q", on: Hit(E), share: FULL }),
    Piece::Fix(Fix::RefundOfWhole { at: "W", on: Hit(Q), share: FULL }),
    Piece::Fix(Fix::RefundOfWhole { at: "W", on: Hit(E), share: FULL }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(Q), share: FULL }),
    Piece::Fix(Fix::RefundOfWhole { at: "E", on: Hit(E), share: FULL }),
    Piece::Fix(Fix::Lasts("E", Slow, Of("E", "GroundDuration"))),
    // The arrows go up and come down, however far.
    Piece::Fix(Fix::Flight("E", "VarusEMissile")),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["W"])),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    // The missing health goes with the next arrow of the Q, on whom that hits.
    Piece::Primed {
        counted: &[Cast(W)],
        needs: Said(1),
        seconds: None,
        on: &[Hit(Q)],
        hits: &[Take("W", "QEmpowerPercentHP")],
        controls: &[],
    },
    Piece::Fix(Fix::Ground("E", Said(0))),
];
