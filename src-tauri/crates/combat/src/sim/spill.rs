//! What a target is no longer there to take moves on to the others being hit. Wasting it would make
//! a fight's length depend on where the steps fall.

use std::ops::Range;

use super::constants::MAX_UNITS;
use super::inbox::Inbox;

/// The least of what is sent at someone that counts as getting through: past that, what would have
/// to be sent to take them down is no longer a number.
const HARDEST: f64 = 1.0e-9;

/// What was sent at each one of a team. Damage is counted before whom it lands on takes its share
/// off, or what moves on from a mage to a wall of armor would go through it as through the mage.
pub(crate) struct Aimed {
    /// 0 for who is out of reach by now.
    pub sent: [f64; MAX_UNITS],
    /// The share of it that got through, and the share that someone else can still be hit with.
    pub soft: [f64; MAX_UNITS],
    pub loose: [f64; MAX_UNITS],
}

impl Aimed {
    pub fn at(team: Range<usize>, inbox: &[Inbox; MAX_UNITS]) -> Self {
        let (none, all) = ([0.0; MAX_UNITS], [1.0; MAX_UNITS]);
        let (mut sent, mut soft, mut loose) = (none, all, none);
        for j in team {
            let landed: f64 = inbox[j].damage.iter().sum();
            if landed > 0.0 {
                sent[j] = landed + inbox[j].blocked;
                soft[j] = f64::max(landed / sent[j], HARDEST);
                loose[j] = (1.0 - inbox[j].stays / landed).clamp(0.0, 1.0);
            }
        }
        Self { sent, soft, loose }
    }

    /// What of `sent` got through in all.
    pub fn typical(&self, team: Range<usize>) -> f64 {
        let (mut sent, mut landed) = (0.0, 0.0);
        for j in team {
            sent += self.sent[j];
            landed += self.sent[j] * self.soft[j];
        }
        if sent > 0.0 {
            landed / sent
        } else {
            1.0
        }
    }
}

/// `passed` was already aimed past someone. `reached` may be below zero; what cannot move on from
/// there is added to `wasted`. Returns what found no one to land on.
pub(crate) fn spill(
    team: Range<usize>,
    (aimed, passed): (&Aimed, f64),
    reached: &mut [f64; MAX_UNITS],
    wasted: &mut [f64; MAX_UNITS],
) -> f64 {
    let Aimed { sent, soft, loose } = aimed;
    let (mut over, mut base) = (passed, 0.0);
    for j in team.clone() {
        if reached[j] < 0.0 {
            over -= reached[j] * loose[j] / soft[j];
            wasted[j] -= reached[j] * (1.0 - loose[j]);
            reached[j] = 0.0;
        } else {
            base += sent[j].min(reached[j] / soft[j]);
        }
    }
    if over <= 0.0 {
        return 0.0;
    }
    let mut placed = 0.0;
    if base > 0.0 {
        for j in team {
            let room = reached[j] / soft[j];
            // The 0.25 keeps a barely scratched bystander from receiving everything at once.
            let extra = over * sent[j].min(room) / (base + 0.25 * over);
            // Nothing left has to be exactly that, or someone who fell would go on at a thread.
            reached[j] = if extra < room {
                (reached[j] - extra * soft[j]).max(0.0)
            } else {
                0.0
            };
            placed += extra.min(room);
        }
    }
    (over - placed).max(0.0)
}

/// Takes `part` of the crowd control and wounds aimed at `from` off it, and gives the share of that
/// which finds someone else to the rest of its team, by how much each is being hit.
pub(crate) fn pass_on(
    team: Range<usize>,
    (from, part, finds): (usize, f64, f64),
    sent: &[f64; MAX_UNITS],
    inbox: &mut [Inbox; MAX_UNITS],
) {
    let others = team.filter(|&k| k != from);
    let all: f64 = others.clone().map(|k| sent[k]).sum();
    if part <= 0.0 || all <= 0.0 {
        return;
    }
    let harm = inbox[from];
    for k in others.filter(|&k| sent[k] > 0.0) {
        inbox[k].take_harm(&harm, part * finds * sent[k] / all);
    }
    // Only its length says how long the longest one was, and it went with the rest.
    let (slow, wound) = (harm.slow_longest, harm.wound_longest);
    inbox[from].take_harm(&harm, -part);
    (inbox[from].slow_longest, inbox[from].wound_longest) = (slow, wound);
}
