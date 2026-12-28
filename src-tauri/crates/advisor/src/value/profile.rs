//! A value written as a sum of judge answers and known amounts, so that all the questions of many
//! paths can be asked together before any of them is added up.

use super::clock::Point;
use super::memo::{Evaluator, Key};
use super::scale::worth_of;
use crate::catalog::Catalog;
use crate::judge::{Held, Scene};

/// What a point of move speed is worth outside of fights, a minute, the same for everyone: the
/// 12 gold a point costs in the basic pair, which has nothing else. It is also what being there
/// more often comes to: half of the time is spent walking, so a point in 380 is 0.13% more of the
/// 0.8 fights a minute, and one more fighter in a fight is worth close to two health bars.
pub const SECONDS_PER_SPEED: f64 = worth_of(12.0);

/// An inventory the evaluator has been told about, with its move speed.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stock {
    id: u32,
    speed: f64,
}

pub(crate) fn stock(catalog: &Catalog, eval: &mut Evaluator<'_>, held: Held) -> Stock {
    let speed: f64 = held
        .items()
        .iter()
        .filter_map(|item| Some(catalog.get(item.id)?.speed))
        .sum();
    Stock {
        id: eval.intern(held),
        speed,
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Profile {
    terms: Vec<(Key, f64)>,
    pub bonus: f64,
    /// What the path has to be ahead by for how rare what is in it is.
    pub doubt: f64,
}

impl Profile {
    fn term(&mut self, key: Key, share: f64) {
        if share <= 0.0 {
            return;
        }
        match self.terms.iter_mut().find(|(k, _)| *k == key) {
            Some((_, sum)) => *sum += share,
            None => self.terms.push((key, share)),
        }
    }

    /// Counts holding `stock` at `point`, for `share` of the whole value.
    pub fn add(&mut self, stock: Stock, point: &Point, share: f64) {
        if share <= 0.0 {
            return;
        }
        self.bonus += share * stock.speed * SECONDS_PER_SPEED;
        for scene in Scene::ALL {
            let weight = share * scene.of(&point.scenes);
            for (anchor, part) in [
                (point.anchor, 1.0 - point.blend),
                (point.anchor + 1, point.blend),
            ] {
                let key = Key {
                    held: stock.id,
                    scene,
                    anchor,
                };
                self.term(key, weight * part);
            }
        }
    }

    pub fn keys<'a>(&'a self) -> impl Iterator<Item = Key> + 'a {
        self.terms.iter().map(|(key, _)| *key)
    }

    /// Meaningful once the evaluator was filled with `keys`.
    pub fn value(&self, eval: &Evaluator<'_>) -> f64 {
        let asked: f64 = self
            .terms
            .iter()
            .map(|(k, share)| share * eval.get(*k))
            .sum();
        self.bonus + asked - self.doubt
    }
}

/// The values of several profiles, asking all they need in one batch.
pub(crate) fn values(eval: &mut Evaluator<'_>, profiles: &[Profile]) -> Vec<f64> {
    eval.fill(profiles.iter().flat_map(Profile::keys).collect());
    profiles.iter().map(|p| p.value(eval)).collect()
}
