use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::Stun;
use gamedata::kit::HitKind::Magic;
use gamedata::kit::Slot::{Q, R};
use gamedata::kit::Trigger::{AnyCast, Takedown};
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{restore, Fix, Num, Piece, Restore, Take};

use Num::{Of, Past, Said};

pub const PIECES: &[Piece] = &[
    Piece::EveryNth {
        counted: &[AnyCast],
        every: Past("P", "MaxStacks"),
        hits: &[],
        per_stack: &[],
        controls: &[("P", Stun)],
    },
    Piece::Fix(Fix::ComesCounted("P")),
    Piece::Fix(Fix::SelfToo("E", MoveSpeed)),
    // Only against who hits the shield.
    Piece::Fix(Fix::When("E", "DamageReturn", IfCondition)),
    // Tibbers' own blows, beside the burn around him.
    Piece::Fix(Fix::Add("R", Magic, "TibbersAADamage", Always)),
    Piece::Proxy {
        slot: R,
        max: Said(1),
        seconds: Some(Of("R", "TibbersLifetime")),
        interval: None,
        hits: &[Take("R", "TibbersAADamage")],
        replaces: false,
    },
    // A kill with it gives the cost back.
    Piece::Fix(Fix::OwnBlow("Q")),
    Piece::Restores(Restore { amount: None, of_cost: Some((Q, Said(1))), ..restore(Q, &[Takedown], "") }),
];
