//! How surely what set something off got to each enemy, which is all that a cooldown each one keeps
//! may spend on it: the attention its source had there, or a whole one of an area over it. It is
//! taken blow by blow, so that a source gets no further by dealing more of them.

use super::constants::MAX_SIDE;
use super::events::Events;
use crate::input::Counted;

/// What `count` blows of one source put on each enemy, all told: uses of an ability, or shots.
pub(crate) type Blows<'a> = (&'a [f64; MAX_SIDE], f64);

/// Keeps in `most` how surely one of them gets to each: what it splits among several adds up to
/// one, and what an area gets to on each is its own.
pub(crate) fn surest(most: &mut [f64; MAX_SIDE], (landed, count): Blows) {
    let total: f64 = landed.iter().sum();
    let one = total.min(count);
    if one > 0.0 {
        for (most, hits) in most.iter_mut().zip(landed) {
            *most = most.max((hits / one).min(1.0));
        }
    }
}

impl Events {
    /// The same for what `counted` names, the most that any of it does. `again` are the on-hit
    /// effects applied once more that set it off too: units may leave no attack of the holder's,
    /// and they are all there is to go by.
    pub fn reached(&self, counted: Counted, again: &[f64; MAX_SIDE]) -> [f64; MAX_SIDE] {
        let mut most = [0.0; MAX_SIDE];
        if counted.attacks {
            let blows: [f64; MAX_SIDE] = std::array::from_fn(|k| self.attacks[k] + again[k]);
            // All of them are one, or a blow that applies twice would reach two enemies.
            surest(&mut most, (&blows, f64::INFINITY));
        }
        for c in self.wrote.each() {
            let own = if counted.abilities & (1 << c) != 0 {
                &self.sure[c]
            } else if counted.attacks {
                &self.sure_on_hit[c]
            } else {
                continue;
            };
            most.iter_mut()
                .zip(own)
                .for_each(|(most, own)| *most = most.max(*own));
        }
        most
    }
}
