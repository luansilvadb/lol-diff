use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::{Ground, Slow, Stun, Suppress};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::When::Always;
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{restore, Fix, Goes, Num, Piece, Restore};

use Num::{Of, Reach, Said};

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
    // Devouring an enemy suppresses them; the slow and the grounding are his own, the speed is for
    // carrying an ally.
    Piece::Fix(Fix::DropControl("R", Slow)),
    Piece::Fix(Fix::DropControl("R", Ground)),
    Piece::Fix(Fix::AddControl("R", Suppress, Of("R", "EnemyDuration"))),
    Piece::Fix(Fix::When("R", "TotalShield", Always)),
    Piece::Fix(Fix::ConditionalBoost("R", MoveSpeed)),
    Piece::Charged {
        slot: R,
        counted: &[Attack, Hit(Q)],
        count: Of("P", "MaxStacks"),
        seconds: Some(Of("P", "Duration")),
    },
    // Swallows a friend, to shield, or an enemy, to hurt.
    Piece::Goes(Goes::To("R", "TotalShield", Whom::OtherAlly)),
    Piece::Goes(Goes::Either("R")),
    Piece::Fix(Fix::Dash { at: "W", distance: Some(Reach("W")), blink: true }),
    // The records of the key itself give it no time.
    Piece::Fix(Fix::CastTime("R", Of("R", "CastTime"))),
    // On one enemy, whatever the record is pointed at.
    Piece::Fix(Fix::LandsOn(&["R"], Target::Single)),
    // How close he has to be to swallow somebody is in no file.
    Piece::Fix(Fix::Reaches("R", Of("R", "250"))),
    // With two enemies or more around he keeps more of it.
    Piece::KeepsMore {
        slot: E,
        share: ("E", "GreyHealthRatioEnhanced*100"),
        over: ("E", "GreyHealthRatio*100"),
        within: Of("E", "ThresholdRadius"),
        seconds: Of("E", "ShieldDuration"),
    },
    // A champion hit gives back the same share of the cost as of the cooldown.
    Piece::Restores(Restore {
        amount: Some(("W", "ChampRefund")),
        of_cost: Some((W, Said(0))),
        ..restore(W, &[Hit(W)], "")
    }),
];
