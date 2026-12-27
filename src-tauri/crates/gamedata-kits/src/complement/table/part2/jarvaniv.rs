use gamedata::kit::BoostStat::AttackSpeed;
use gamedata::kit::ControlKind::KnockUp;
use gamedata::kit::Slot::{E, Q};
use gamedata::kit::Trigger::{Cast, Hit};
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{Fix, Gain, Goes, Num, Piece};

use Num::{Reach, Said};

// The standard gives him, near it, once more what he always has.
pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropBoosts("E")),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: AttackSpeed, value: "BaseAuraAS*100", less: None },
        Some(Num::Of("E", "Effect4Amount")),
    )),
    Piece::Fix(Fix::Grant(Gain { at: "E", stat: AttackSpeed, value: "PermanentAttackSpeed*100", less: None })),
    // Where it stands, the allies have it too.
    Piece::Goes(Goes::Boost("E", AttackSpeed, Whom::Team)),
    Piece::Fix(Fix::NoCast(&["W", "E", "R"])),
    // The records hold the animation, which ends before he can act.
    Piece::Fix(Fix::CastTime("Q", Num::Hundredths(40))),
    // To the standard, which comes down where he wants to be.
    Piece::Fix(Fix::Dash { at: "Q", distance: Some(Reach("Q")), blink: false }),
    // It is aimed at one, and reaches those around as well.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Area)),
    // How long it stands, which no record says.
    Piece::Fix(Fix::ShieldLasts("W", Said(4))),
    // Through the standard, which he puts down first.
    Piece::Primed {
        counted: &[Cast(E)],
        needs: Num::Said(1),
        seconds: Some(Num::Of("E", "Effect4Amount")),
        on: &[Hit(Q)],
        hits: &[],
        controls: &[("Q", KnockUp)],
    },
];
