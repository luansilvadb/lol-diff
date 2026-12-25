use gamedata::kit::BoostStat::{AttackSpeed, MoveSpeed};
use gamedata::kit::ControlKind::{Root, Slow};
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Trigger::{AbilityHit, Attack};
use gamedata::kit::When::{Always, AtBest};

use super::super::super::piece::{Fix, Gain, Num, Piece};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // The bonus is Nunu's too, once every ten seconds on the same target.
    Piece::Rhythm {
        counted: &[Attack, AbilityHit],
        per_attack: None,
        every: Said(1),
        wait: Some(("P", "10")),
        hits: &[],
        controls: &[],
        gains: &[
            Gain { at: "P", stat: AttackSpeed, value: "ASIncrease*100", less: None },
            Gain { at: "P", stat: MoveSpeed, value: "MSIncrease*100", less: None },
        ],
        lasts: Some(Of("P", "BloodBoilBaseDuration")),
    },
    // Three throws of three.
    Piece::Fix(Fix::Count("E", "TotalSnowballDamage", Said(9))),
    Piece::Fix(Fix::DropControl("E", Slow)),
    Piece::Fix(Fix::AddSlow { at: "E", percent: "SlowAmount*-100", seconds: Of("E", "SlowDuration") }),
    Piece::Fix(Fix::DropControl("E", Root)),
    Piece::Fix(Fix::AddControl("E", Root, Said(1))),
    Piece::Fix(Fix::LastsBy("E", Root, "RootDuration")),
    Piece::Fix(Fix::Instantly("R", "TotalShieldAmount")),
    // Few enemies stay for the whole channel.
    Piece::Fix(Fix::When("R", "MaximumDamage", AtBest)),
    Piece::Fix(Fix::Add("R", Magic, "MinDamage", Always)),
];
