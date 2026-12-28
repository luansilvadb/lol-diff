use gamedata::kit::BoostStat::{AttackRange, AttackSpeed};
use gamedata::kit::Circumstance::Struck;
use gamedata::kit::Trigger::{AbilityHit, AnyCast, Attack};
use gamedata::kit::{LeapTo, Slot::P, Target};

use super::super::super::piece::{restore, Fix, Gain, Goes, Num, Piece, Restore, Take};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Each cast readies one attack: faster, longer and with the damage.
    Piece::Fix(Fix::DropBoosts("P")),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackSpeed, value: "Calc_Attack_Speed", less: None },
        Some(Of("P", "Attack_Buff_Duration")),
    )),
    Piece::Fix(Fix::Boost(
        Gain { at: "P", stat: AttackRange, value: "Attack_Range_Amount", less: None },
        Some(Of("P", "Attack_Buff_Duration")),
    )),
    Piece::Stacking {
        counted: &[AnyCast],
        max: Num::Said(1),
        seconds: Of("P", "Attack_Buff_Duration"),
        boosts_of: Some("P"),
        gains: &[],
    },
    Piece::Primed {
        counted: &[AnyCast],
        needs: Num::Said(1),
        seconds: Some(Of("P", "Attack_Buff_Duration")),
        on: &[Attack],
        hits: &[Take("P", "Calc_OnHit_Damage_Flat")],
        controls: &[],
    },
    // The attack after each ability gives energy back.
    Piece::Restores(Restore { woven: true, ..restore(P, &[AnyCast], "Calc_OnHit_Energy_Refund") }),
    // And moves the champion as it ends, wherever it is pointed.
    Piece::Fix(Fix::DashWith { at: "P", distance: Of("P", "Buffer_Dash_Distance"), barefoot: None, with: AnyCast }),
    // In full only with the edge of the sweep.
    Piece::Fix(Fix::UsuallyLess("Q", "Calc_Damage_1_Max", Of("Q", "Damage_1_Min_Ratio"))),
    // The dash out of the ability strikes once more.
    Piece::Fix(Fix::Count("E", "Calc_Damage_Flat", Num::Said(2))),
    Piece::Fix(Fix::Drop("R", "Calc_Omnivamp")),
    Piece::Drain { slot: None, seconds: None, on: &[AbilityHit], share: ("R", "Calc_Omnivamp") },
    // Not the short lockouts the records time.
    Piece::Fix(Fix::NoCast(&["W", "E"])),
    Piece::Goes(Goes::Leap("R", LeapTo::Enemy)),
    // The chain goes all around her: there is no side to step to.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Area)),
    Piece::Goes(Goes::Aimed("E", false)),
    // How wide the sweep and the slam are is in no file.
    Piece::Goes(Goes::Width("Q", Of("Q", "400"))),
    Piece::Goes(Goes::Width("R", Of("R", "130"))),
    Piece::Fix(Fix::HitNeeds("W", "Calc_Damage_High", Struck)),
];
