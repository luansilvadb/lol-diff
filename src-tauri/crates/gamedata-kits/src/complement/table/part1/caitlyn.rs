use gamedata::kit::Slot::{E, W};
use gamedata::kit::Trigger::{Attack, Cast};

use super::super::super::piece::{Num, Piece, Take};

use Num::Past;

pub const PIECES: &[Piece] = &[
    Piece::Mark {
        applied: &[Cast(W)],
        spent: &[Attack],
        seconds: None,
        hits: &[Take("P", "HeadShotBonusDamage"), Take("W", "HeadshotBonusDamage")],
    },
    Piece::Mark { applied: &[Cast(E)], spent: &[Attack], seconds: None, hits: &[Take("P", "HeadShotBonusDamage")] },
    Piece::EveryNth {
        counted: &[Attack],
        every: Past("P", "AttacksPerHeadshot"),
        hits: &[Take("P", "HeadShotBonusDamage")],
        per_stack: &[],
        controls: &[],
    },
];
