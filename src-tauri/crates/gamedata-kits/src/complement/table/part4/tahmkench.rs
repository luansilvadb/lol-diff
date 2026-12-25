use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::{Ground, Slow, Stun, Suppress};
use gamedata::kit::Slot::{E, Q, R};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // The stun spends three stacks of the passive, which attacks and the tongue leave.
    Piece::Primed {
        counted: &[Attack, Hit(Q)],
        needs: Of("P", "MaxStacks"),
        seconds: Some(Of("P", "Duration")),
        on: &[Hit(Q)],
        hits: &[],
        controls: &[("Q", Stun)],
    },
    Piece::Fix(Fix::Dash { at: "W", distance: None, blink: true }),
    // He is under the water until he comes out.
    Piece::Fix(Fix::CastTime("W", Of("W", "AoEDelayFromChannelStart"))),
    Piece::KeepsDamage {
        slot: E,
        share: ("E", "GreyHealthRatio*100"),
        max: Some(("E", "GreyHealthMaximum")),
        seconds: Of("E", "ShieldDuration"),
        healed: Some(("E", "GreyHealthHealingRatio")),
    },
    // Devouring an enemy suppresses them; the slow and the grounding are his own, the shield and
    // the speed are for carrying an ally.
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropControl("R", Ground)),
    Piece::Fix(Fix::AddControl("R", Suppress, Of("R", "EnemyDuration"))),
    Piece::Fix(Fix::When("R", "TotalShield", IfCondition)),
    Piece::Fix(Fix::ConditionalBoost("R", MoveSpeed)),
    Piece::Charged {
        slot: R,
        counted: &[Attack, Hit(Q)],
        count: Of("P", "MaxStacks"),
        seconds: Some(Of("P", "Duration")),
    },
];
