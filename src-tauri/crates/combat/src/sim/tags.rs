//! What is on someone for others to make use of: controls and slows by themselves, the rest while
//! what a packet left lasts.

use super::board::Board;
use super::roster::Roster;
use super::smooth::covered;
use crate::input::Tag;

/// Share of the step in which fighter `j` carries `tag`, by what was on it as the step began:
/// everyone acts on the same picture.
pub(crate) fn tagged(roster: &Roster, board: &Board, dt: f64, j: usize, tag: Tag) -> f64 {
    let state = &board.state[j];
    let by_itself = match tag {
        Tag::Airborne => state.airborne,
        Tag::Stunned => state.stun,
        Tag::Rooted => state.root,
        Tag::Immobilized => state.stun.max(state.root),
        Tag::Slowed => state.slow_left,
        Tag::Impaired => state.stun.max(state.root).max(state.slow_left),
        Tag::Poisoned | Tag::Mark(_) => 0.0,
    };
    let mods = &board.memory[j].mods;
    let left = roster
        .tags
        .iter()
        .filter(|(_, put)| *put == tag)
        .map(|&(id, _)| mods[id].0)
        .fold(by_itself, f64::max);
    covered(left, dt)
}
