//! What goes with the choices that are no item: the keystone, and the basic ability finished before
//! the others. Whoever brings the keystone of one way to play a champion builds for that way.

use std::collections::BTreeMap;

use advisor::Apart;
use serde::{Deserialize, Serialize};

/// Added to the id of a choice, so that a keystone is never taken for the item of the same number.
const CHOSEN: u32 = 1_000_000;
/// Basic abilities: a choice up to this one is one of them, and the others are keystones.
pub(super) const ABILITIES: u32 = 3;

/// The name a keystone goes by in `Choices`.
pub fn keystone(id: u32) -> u32 {
    CHOSEN + id
}

/// The same of finishing first the basic ability in this place, from 0.
pub fn first_ability(place: usize) -> u32 {
    CHOSEN + 1 + place as u32
}

/// Of a champion in a lane. Where there is none of it nothing is refused.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(
    from = "(Vec<Vec<u32>>, Vec<Vec<u32>>)",
    into = "(Vec<Vec<u32>>, Vec<Vec<u32>>)"
)]
pub struct Choices {
    /// Choices and the items, boots and other choices that do not go with them.
    pub apart: Apart,
    /// Items that whoever makes a choice did try, though too few people play the champion that way
    /// for the lane to say so. Only of choices that would be left without a whole build.
    pub own: BTreeMap<u32, Vec<u32>>,
}

/// As it is written, each list is a choice and all that does not go with it, or all its own items.
impl From<(Vec<Vec<u32>>, Vec<Vec<u32>>)> for Choices {
    fn from((apart, own): (Vec<Vec<u32>>, Vec<Vec<u32>>)) -> Choices {
        let split = |list: &Vec<u32>| list.split_first().map(|(&one, all)| (one, all.to_vec()));
        let named = |id: u32| if id <= ABILITIES { CHOSEN + id } else { id };
        let pairs = apart.iter().filter_map(split).flat_map(|(one, others)| {
            let one = CHOSEN.saturating_add(one);
            let others = others.into_iter().map(named);
            others.map(move |other| (one.min(other), one.max(other)))
        });
        let own = own.iter().filter_map(split);
        Choices {
            apart: Apart(pairs.collect()),
            own: own
                .map(|(one, items)| (CHOSEN.saturating_add(one), items))
                .collect(),
        }
    }
}

impl From<Choices> for (Vec<Vec<u32>>, Vec<Vec<u32>>) {
    fn from(all: Choices) -> Self {
        let mut lists: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (other, one) in all.apart.0 {
            let other = if other > CHOSEN {
                other - CHOSEN
            } else {
                other
            };
            lists
                .entry(one.saturating_sub(CHOSEN))
                .or_default()
                .push(other);
        }
        let written = |(one, others): (u32, Vec<u32>)| [vec![one], others].concat();
        let own = all
            .own
            .into_iter()
            .map(|(one, items)| (one.saturating_sub(CHOSEN), items));
        (
            lists.into_iter().map(written).collect(),
            own.map(written).collect(),
        )
    }
}
