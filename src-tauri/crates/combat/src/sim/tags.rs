//! What is on someone for others to make use of: controls and slows by themselves, the rest while
//! what a packet left lasts.

use super::board::Board;
use super::roster::Roster;
use super::smooth::covered;
use crate::input::{ControlKind, Tag};

/// Share of the step in which fighter `j` carries `tag`, by what was on it as the step began:
/// everyone acts on the same picture.
pub(crate) fn tagged(roster: &Roster, board: &Board, dt: f64, j: usize, tag: Tag) -> f64 {
    let state = &board.state[j];
    let (stun, root) = (state.held(ControlKind::Stun), state.held(ControlKind::Root));
    let by_itself = match tag {
        Tag::Airborne => state.held(ControlKind::Airborne),
        Tag::Stunned => stun,
        Tag::Rooted => root,
        Tag::Immobilized => stun.max(root),
        Tag::Slowed => state.slowed(),
        Tag::Impaired => stun.max(root).max(state.slowed()),
        Tag::Poisoned | Tag::Mark(_) => 0.0,
    };
    let mods = board.mods.on(j);
    let left = roster
        .tags
        .iter()
        .filter(|(_, put)| *put == tag)
        .map(|&(id, _)| mods[id].0)
        .fold(by_itself, f64::max);
    covered(left, dt)
}
