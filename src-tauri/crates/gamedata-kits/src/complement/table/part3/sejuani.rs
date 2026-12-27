use gamedata::kit::BoostStat::{Armor, MagicResist};
use gamedata::kit::ControlKind::{Slow, Stun};
use gamedata::kit::Slot::{E, R, W};
use gamedata::kit::Target;
use gamedata::kit::Trigger::{AbilityHit, Attack, Hit};

use super::super::super::piece::{Fix, Gain, Num, Piece, Take};

use Num::{Hundredths, Of, Said};

pub const PIECES: &[Piece] = &[
    // The first attack on whom she has stunned.
    Piece::Mark {
        applied: &[Hit(E), Hit(R)],
        spent: &[Attack],
        seconds: Some(Of("R", "EmpoweredStunDuration")),
        hits: &[Take("P", "PercentHPDamage")],
    },
    // The armor is gone soon after the first blow, and forms again only out of a fight: five times that
    // wait is once in any fight.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Rhythm {
        counted: &[Attack, AbilityHit],
        per_attack: None,
        every: Num::Said(1),
        wait: Some(("P", "FrostArmorOOC*5")),
        hits: &[],
        controls: &[],
        gains: &[
            Gain { at: "P", stat: Armor, value: "TotalArmorTooltip", less: None },
            Gain { at: "P", stat: MagicResist, value: "TotalMRTooltip", less: None },
        ],
        lasts: Some(Of("P", "FrostArmorDuration")),
    },
    Piece::Fix(Fix::Dash { at: "Q", distance: Some(Of("Q", "MaxTravelDistance")), blink: false }),
    Piece::Fix(Fix::NoCast(&["Q"])),
    // Two swings, a second from the first to the end of the second.
    Piece::Fix(Fix::CastTime("W", Num::Said(1))),
    // Four stacks of frost first; both swings of the flail leave one.
    Piece::Charged {
        slot: E,
        counted: &[Attack, Hit(W), Hit(W)],
        count: Of("E", "MaxStacks"),
        seconds: Some(Of("E", "StackDuration")),
    },
    Piece::Fix(Fix::TargetCooldown("E", "PerChampionCD")),
    // From any distance but point-blank it is the stronger one.
    Piece::Fix(Fix::Drop("R", "MinorDamageTooltip")),
    Piece::Fix(Fix::DropControl("R", Stun)),
    Piece::Fix(Fix::AddControl("R", Stun, Of("R", "EmpoweredStunDuration"))),
    // The storm slows the others, not the one it hit.
    Piece::Fix(Fix::Conditional("R", Slow)),
    // The records give it no time.
    Piece::Fix(Fix::CastTime("E", Hundredths(25))),
    // It stuns the first it meets; the storm around that one hurts and slows the others.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    Piece::Spreads {
        on: &[Hit(R)],
        every: Said(1),
        cooldown: None,
        over: Target::Area,
        from: None,
        also: &[Take("R", "TotalDamageTooltip")],
        only: &[],
        controls: &[("R", Slow)],
    },
];
