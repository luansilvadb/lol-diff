use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::Fear;
use gamedata::kit::Slot::E;
use gamedata::kit::StateKind::{CcImmune, SpellShield};
use gamedata::kit::Trigger::Attack;
use gamedata::kit::{LeapTo, Refunded, Target};

use super::super::super::piece::{spreads_every, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Reach};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::ReplacesAttack("P", "TotalDamageNoCrit")),
    Piece::OnCooldown {
        counted: &[Attack],
        cooldown: Of("P", "Cooldown"),
        hits: &[Take("P", "TotalDamageNoCrit"), Take("P", "TotalHealing")],
    },
    // The larger figure is the one against champions.
    Piece::Fix(Fix::Refund {
        at: "P",
        on: Attack,
        what: Refunded::Itself,
        seconds: Some("AAChampMonsterCDR"),
        share: None,
    }),
    Piece::Fix(Fix::DropState("W", CcImmune)),
    Piece::Fix(Fix::State("W", SpellShield, Some(Of("W", "ShieldDuration")))),
    Piece::Fix(Fix::DropControl("E", Fear)),
    Piece::Fix(Fix::AddControl("E", Fear, Of("E", "CCDuration"))),
    Piece::Fix(Fix::LastsBy("E", Fear, "CCDuration")),
    // Only towards a feared enemy.
    Piece::Fix(Fix::DropBoost("E", MoveSpeed)),
    Piece::Fix(Fix::Boost(
        Gain { at: "E", stat: MoveSpeed, value: "TooltipFearMS*100", less: None },
        Some(Of("E", "CCDuration")),
    )),
    Piece::Fix(Fix::ConditionalBoost("E", MoveSpeed)),
    Piece::Fix(Fix::Dash { at: "R", distance: None, blink: false }),
    Piece::Fix(Fix::Dash { at: "R", distance: Some(Reach("R")), blink: false }),
    Piece::Goes(Goes::Leap("R", LeapTo::Enemy)),
    // The records time the animation: none of them makes the champion stop.
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    // Only who stays on the leash to its end is afraid.
    Piece::Later {
        slot: E,
        seconds: Of("E", "LeashDuration"),
        within: Some(Of("E", "LeashBreakRange")),
        hits: &[],
        controls: &[("E", Fear)],
    },
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    // The blow is for everyone around.
    spreads_every(&[Attack], ("P", "Cooldown"), Target::Area, &[Take("P", "TotalDamageNoCrit")]),
];
