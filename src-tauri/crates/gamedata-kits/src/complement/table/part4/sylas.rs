use super::super::super::piece::{Num, Piece, Take};

use Num::Of;

pub const PIECES: &[Piece] =
    &[Piece::AfterCast { seconds: Some(Of("P", "PassiveDuration")), hits: &[Take("P", "PassiveDamage")] }];
