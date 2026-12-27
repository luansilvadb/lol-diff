use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Circumstance::Far;
use gamedata::kit::ControlKind::Fear;
use gamedata::kit::Slot::{Q, W};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Each hit leaves a stack, so what comes back grows; the reading had one stack for ever.
    Piece::Fix(Fix::DropRefunds("Q")),
    Piece::Ramps {
        slot: Q,
        max: Of("Q", "MaxStacks"),
        seconds: Of("Q", "BuffDuration"),
        sooner: ("Q", "RampageCooldownReduction"),
        stronger: ("Q", "RampageBonusDamagePerc"),
    },
    Piece::Drain { slot: Some(W), seconds: Some(Of("W", "BuffDuration")), on: &[], share: ("W", "LeechAmount") },
    Piece::Fix(Fix::Explained("W", "healing")),
    Piece::Fix(Fix::NoCast(&["W", "E"])),
    Piece::Fix(Fix::Reaches("R", Of("R", "MaxDashRange"))),
    // Both grow on the way there.
    Piece::Fix(Fix::HitNeeds("E", "MaxDamage", Far)),
    Piece::Fix(Fix::RaisesUpTo(Gain { at: "E", stat: MoveSpeed, value: "MaxMoveSpeed*100", less: None })),
    Piece::Fix(Fix::BoostNeeds("E", MoveSpeed, Far)),
    Piece::Fix(Fix::ControlNeeds("R", Fear, Far)),
];
