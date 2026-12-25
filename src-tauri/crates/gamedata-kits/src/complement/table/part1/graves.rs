use gamedata::kit::When::IfCondition;

use super::super::super::piece::{Fix, Num, Piece, Take};

use Num::Said;

pub const PIECES: &[Piece] = &[
    Piece::Fix(Fix::Count("P", "MultiBulletDamage", Said(3))),
    Piece::AttackIs { hits: &[Take("P", "SingleBulletDamage"), Take("P", "MultiBulletDamage")] },
    Piece::Magazine { shots: Said(2), reload: None, last: &[] },
    Piece::Fix(Fix::When("R", "FalloffDamage", IfCondition)),
];
