//! What a piece puts on the ground: whoever stands there walks out of it.

use gamedata::gear::{Effect as Does, On, Piece};

use crate::context::ordinary;

/// The radius of a circle that is put somewhere in range and takes its time to come down. What goes
/// off around its owner, or on whom it hit, has no range of its own and goes along with them.
pub(super) fn circle(piece: &Piece) -> Option<f64> {
    let late = piece.effects.iter().any(|does| matches!(does, Does::Delayed { .. }));
    piece.radius.filter(|_| late && piece.on == On::Area && piece.range.is_some())
}

/// Seconds an ordinary champion, slowed by `slow`, stays on the ground that a piece covers.
pub(super) fn stay(piece: &Piece, slow: f64) -> Option<f64> {
    let radius = piece.radius.filter(|_| piece.on == On::Area)?;
    Some(radius / (ordinary().base_move_speed * (1.0 - slow).max(0.1)))
}
