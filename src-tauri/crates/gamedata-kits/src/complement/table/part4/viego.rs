use gamedata::kit::BoostStat::MoveSpeed;
use gamedata::kit::Slot::{Q, W};
use gamedata::kit::StateKind::Invisible;
use gamedata::kit::Trigger::{Attack, Hit, Takedown};

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::{Of, Said};

pub const PIECES: &[Piece] = &[
    // By taking over a dead enemy, whose keys no sheet of his can hold. What is his own is the heal, the
    // speed while he is one, and an ultimate that is ready again.
    Piece::OnCooldown { counted: &[Takedown], cooldown: Said(1), hits: &[Take("P", "PercentHealthHeal")] },
    Piece::Fix(Fix::Renewed("R", Takedown)),
    Piece::Fix(Fix::DefaultCast(&["R"])),
    Piece::Fix(Fix::ConditionalBoost("P", MoveSpeed)),
    Piece::Mark {
        applied: &[Hit(Q), Hit(W)],
        spent: &[Attack],
        seconds: Some(Of("Q", "MarkDuration")),
        hits: &[Take("Q", "SecondAttackDamage"), Take("Q", "HealModVsChamps")],
    },
    // The words speak of the mist of another key, whose camouflage ends as he attacks.
    Piece::Fix(Fix::DropState("W", Invisible)),
    Piece::Fix(Fix::DropState("E", Invisible)),
    Piece::Fix(Fix::ConditionalBoost("E", MoveSpeed)),
];
