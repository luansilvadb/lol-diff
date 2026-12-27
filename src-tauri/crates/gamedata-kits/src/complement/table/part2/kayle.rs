use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::Slot::{E, R};
use gamedata::kit::Trigger::{Attack, Hit};
use gamedata::kit::{Target, Whom};

use super::super::super::piece::{passes_on, spreads, Fix, Gain, Goes, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::ReachByLevel(
        "P",
        &[("LevelForPassiveRank1", "UpgradedAttackRange"), ("LevelForPassiveRank3", "FinalAttackRange")],
    )),
    Piece::Fix(Fix::DropBoost("P", AttackSpeed)),
    Piece::Fix(Fix::BoostLasts("P", MoveSpeed, Of("P", "EnrageDuration"))),
    Piece::Stacking {
        counted: &[Attack],
        max: Of("P", "EnrageMaxStacks"),
        seconds: Of("P", "EnrageDuration"),
        boosts_of: None,
        gains: &[Gain { at: "P", stat: AttackSpeed, value: "EnrageASPerStack", less: None }],
    },
    // The waves come late in the game, and only at full stacks.
    Piece::Fix(Fix::HitFromLevel("P", "PassiveWaveDamage", "LevelForPassiveRank2")),
    Piece::Fix(Fix::Crit("P", "PassiveWaveDamage")),
    Piece::AtMaxStacks {
        counted: &[Attack],
        max: Of("P", "EnrageMaxStacks"),
        seconds: Of("P", "EnrageDuration"),
        hits: &[Take("P", "PassiveWaveDamage")],
        times: None,
    },
    Piece::Goes(Goes::Boost("W", MoveSpeed, Whom::Both)),
    // The swords fall when she can be hurt again.
    Piece::Later {
        slot: R,
        seconds: Of("R", "InvulnDuration"),
        within: Some(Of("R", "AoERadius")),
        hits: &[Take("R", "TotalDamage")],
        controls: &[],
    },
    // The waves go on past the target; from the same level on, so does the blow of the E.
    spreads(&[Attack], Target::Line, &[Take("P", "PassiveWaveDamage")]),
    Piece::Fix(Fix::AddPartOf {
        at: "P",
        of: Take("E", "ActiveTotalExecuteDamage"),
        share: None,
        count: Said(1),
        kind: None,
    }),
    Piece::Fix(Fix::NextAttack("P", "ActiveTotalExecuteDamage")),
    Piece::Fix(Fix::HitFromLevel("P", "ActiveTotalExecuteDamage", "LevelForPassiveRank2")),
    // What the explosion deals to the others takes critical strikes.
    Piece::Fix(Fix::Crit("P", "ActiveTotalExecuteDamage")),
    passes_on(&[Hit(E)], Target::Area, &[Take("P", "ActiveTotalExecuteDamage")]),
];
