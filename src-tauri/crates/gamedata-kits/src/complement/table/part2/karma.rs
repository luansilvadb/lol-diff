use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::ControlKind::Root;
use gamedata::kit::Refunded;
use gamedata::kit::Slot::W;
use gamedata::kit::Trigger::AbilityHit;
use gamedata::kit::When::{Always, IfCondition};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::DropRefunds("P")),
    Piece::Fix(Fix::Refund {
        at: "P",
        on: AbilityHit,
        what: Refunded::Ultimate,
        seconds: Some("SpellMantraRefund"),
        share: None,
    }),
    // The tether holds in most fights: it hurts again and roots.
    Piece::Fix(Fix::When("W", "InitialDamage", Always)),
    Piece::Fix(Fix::Certain("W", Root)),
    Piece::Fix(Fix::SelfToo("E", MoveSpeed)),
    Piece::Fix(Fix::NoCast(&["E", "R"])),
    Piece::Fix(Fix::Drop("R", "REBonusShieldArea")),
    // The mantra empowers one of the keys: the first is the one counted.
    Piece::Fix(Fix::When("R", "RWHealAmount", IfCondition)),
    // As the tether starts and as it ends.
    Piece::Fix(Fix::Count("R", "RWHealAmount", Said(2))),
    Piece::Fix(Fix::Conditional("R", Root)),
    Piece::Fix(Fix::When("R", "REBonusShield", IfCondition)),
    Piece::Fix(Fix::BoostLasts("R", MoveSpeed, Of("E", "MoveSpeedDuration"))),
    // Only who stays tied to her to the end.
    Piece::Later {
        slot: W,
        seconds: Of("W", "TetherDuration"),
        within: Some(Of("W", "LeashBreakRange")),
        hits: &[Take("W", "InitialDamage")],
        controls: &[("W", Root)],
    },
    Piece::Fix(Fix::ShieldLasts("R", Of("E", "ShieldDuration"))),
];
