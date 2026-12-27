use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::Circumstance::Stance;
use gamedata::kit::Target;
use gamedata::kit::When::AtBest;

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::Of;

pub const PIECES: &[Piece] = &[
    // Overheated he casts nothing, but his fists are faster and hotter. The heat of a whole round of
    // keys, some twenty seconds of them, fills it once: its time is a twentieth each second of that,
    // and every attack carries that share of what the overheated ones do.
    Piece::Fix(Fix::DropBoost("P", AttackSpeed)),
    Piece::Fix(Fix::Grant(Gain { at: "P", stat: AttackSpeed, value: "OverheatAS*0.2", less: None })),
    Piece::Fix(Fix::Scale("P", "TotalBaseDamage", Of("P", "OverheatDuration*0.05"))),
    Piece::Fix(Fix::Over("Q", "FlatDamage", Of("Q", "FlamespitterDuration"))),
    Piece::Fix(Fix::Over("Q", "EmpoweredDamage", Of("Q", "FlamespitterDuration"))),
    Piece::Fix(Fix::When("W", "EmpoweredShield", AtBest)),
    Piece::Fix(Fix::NoCast(&["Q", "W", "R"])),
    // It goes no farther than the first it meets.
    Piece::Fix(Fix::LandsOn(&["E"], Target::Single)),
    Piece::Fix(Fix::Ground("R", Of("R", "BurnLingerTime"))),
    // In the danger zone, which he fights to stay in.
    Piece::Fix(Fix::HitNeeds("Q", "EmpoweredDamage", Stance)),
    Piece::Fix(Fix::HitNeeds("W", "EmpoweredShield", Stance)),
    Piece::Fix(Fix::BoostNeeds("W", MoveSpeed, Stance)),
    Piece::Fix(Fix::HitNeeds("E", "EmpDamage", Stance)),
];
