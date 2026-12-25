//! Damage beyond what a target had left moves on to the others. Wasting it would make a fight's
//! length jump each time a death slid from one step to the next.

use std::ops::Range;

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::inbox::Inbox;

/// `left` is the health and shields of each fighter of `team`, indexed like `inbox`.
pub(crate) fn spill(inbox: &mut [Inbox; MAX_UNITS], team: Range<usize>, left: &[f64; MAX_UNITS]) {
    let (mut over, mut base) = (0.0, 0.0);
    let mut owed = [0.0; MAX_SIDE];
    for j in team.clone() {
        let incoming: f64 = inbox[j].damage.iter().sum();
        let excess = incoming - left[j];
        // Only a target that was hit can have damage left over.
        if excess > 0.0 && incoming > 0.0 {
            over += excess;
            for (owed, dealt) in owed.iter_mut().zip(inbox[j].damage) {
                *owed += excess * dealt / incoming;
            }
        } else {
            base += incoming.min(-excess);
        }
    }
    if over <= 0.0 || base <= 0.0 {
        return;
    }
    for j in team {
        let incoming: f64 = inbox[j].damage.iter().sum();
        let room = (left[j] - incoming).max(0.0);
        // The 0.25 keeps a barely scratched bystander from receiving everything at once.
        let extra = (over * incoming.min(room) / (base + 0.25 * over)).min(room);
        for (dealt, owed) in inbox[j].damage.iter_mut().zip(owed) {
            *dealt += extra * owed / over;
        }
    }
}
