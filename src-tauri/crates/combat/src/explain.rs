//! A fight with its books open: what each ability and effect did.

use crate::input::Fighter;
use crate::outcome::{Outcome, Part, SimError};
use crate::scene::Scene;
use crate::sim::ledger::Book;
use crate::simulate::{fight, How};

/// Like `simulate`, also telling what each ability and effect did.
pub fn simulate_explained(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
) -> Result<(Outcome, Vec<Part>), SimError> {
    let mut book = Book::default();
    let (outcome, orders) = fight(scene, [mine, theirs], &How::default(), &mut book)?;
    let mut parts = Vec::new();
    let all = mine.len() + theirs.len();
    for (slot, lines) in book.units.iter().enumerate().take(all) {
        let side = usize::from(slot >= mine.len());
        let fighter = orders[side][slot - side * mine.len()];
        for &(source, line) in lines {
            let [damage, aid, mitigated, control_seconds] = line.total;
            parts.push(Part {
                mine: side == 0,
                fighter,
                source,
                damage,
                aid,
                mitigated,
                control_seconds,
            });
        }
    }
    parts.sort_by_key(|part| (!part.mine, part.fighter, part.source));
    Ok((outcome, parts))
}
