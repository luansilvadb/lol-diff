//! Rune pages the game lets anyone take, and the ones next to them.

use std::collections::{BTreeMap, BTreeSet};

use fighters::Sheets;

use super::outside::blind;

/// The game's three rows of stat shards, which the sheets do not tell.
const SHARD_ROWS: [[u32; 3]; 3] = [[5008, 5005, 5007], [5008, 5010, 5001], [5011, 5013, 5001]];
/// Pairs of the second tree tried in the place of one.
const PAIRS: usize = 10;

/// What each rune brings by itself.
pub(super) type Solo = BTreeMap<u32, f64>;

/// Runes, shards and spells together. In this order they are also compared, so that equal ones
/// always come out the same.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Loadout {
    /// The keystone, the other three of its tree, and two of another tree.
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
}

impl Loadout {
    pub fn keystone(&self) -> Option<u32> {
        self.runes.first().copied()
    }
}

/// Puts `pieces` in `page` from the place `at` on, as far as there are places.
pub(super) fn put<'p>(page: &mut [u32], at: usize, pieces: impl IntoIterator<Item = &'p u32>) {
    for (place, piece) in page.iter_mut().skip(at).zip(pieces) {
        *place = *piece;
    }
}

/// The runes there are to choose from, by tree and row, each row in the order of the ids.
pub(crate) struct Trees(BTreeMap<u32, [Vec<u32>; 4]>);

impl Trees {
    pub fn new(sheets: &Sheets) -> Trees {
        let mut all: BTreeMap<u32, [Vec<u32>; 4]> = BTreeMap::new();
        let mut hidden = BTreeSet::new();
        for rune in sheets.runes() {
            if let Some(row) = all
                .entry(rune.tree)
                .or_default()
                .get_mut(usize::from(rune.row))
            {
                row.push(rune.id);
            }
            if blind(rune) {
                hidden.insert(rune.id);
            }
        }
        for row in all.values_mut().flatten() {
            row.sort_unstable();
            // Nothing is known for or against what no fight shows: it only fills a row that has
            // nothing else.
            if row.iter().any(|id| !hidden.contains(id)) {
                row.retain(|id| !hidden.contains(id));
            }
        }
        Trees(all)
    }

    pub fn all(&self) -> Vec<u32> {
        self.0.values().flatten().flatten().copied().collect()
    }

    fn tree(&self, rune: u32) -> Option<u32> {
        let mut trees = self.0.iter();
        let has = |rows: &[Vec<u32>; 4]| rows.iter().any(|row| row.contains(&rune));
        trees.find(|(_, rows)| has(rows)).map(|(&tree, _)| tree)
    }

    /// Every two runes of different rows of a tree other than `first`, those that bring most by
    /// themselves in front.
    fn pairs(&self, first: u32, solo: &Solo) -> Vec<[u32; 2]> {
        let worth = |id: &u32| solo.get(id).copied().unwrap_or(0.0);
        let mut out: Vec<(f64, [u32; 2])> = Vec::new();
        for (_, rows) in self.0.iter().filter(|(&tree, _)| tree != first) {
            let [_, first, second, third] = rows;
            for (above, below) in [(first, second), (first, third), (second, third)] {
                for a in above {
                    out.extend(below.iter().map(|b| (worth(a) + worth(b), [*a, *b])));
                }
            }
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        out.into_iter().map(|(_, pair)| pair).collect()
    }

    /// The pages that look best by the sum of what each rune brings alone: the best one of every
    /// keystone with each of its best few pairs.
    pub fn promising(&self, solo: &Solo, pairs: usize) -> Vec<Vec<u32>> {
        let worth = |id: &u32| solo.get(id).copied().unwrap_or(0.0);
        // The first of equals, as the ids come.
        let best = |row: &Vec<u32>| {
            let better = |a: u32, b: &u32| if worth(b) > worth(&a) { *b } else { a };
            let first = row.first().copied()?;
            Some(row.iter().fold(first, better))
        };
        let mut out: Vec<(f64, Vec<u32>)> = Vec::new();
        for (&tree, rows) in &self.0 {
            let rest: Vec<u32> = rows[1..].iter().filter_map(best).collect();
            let sides = self.pairs(tree, solo);
            for &keystone in &rows[0] {
                for side in sides.iter().take(pairs) {
                    let page = [&[keystone], rest.as_slice(), side].concat();
                    out.push((page.iter().map(worth).sum(), page));
                }
            }
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        out.into_iter().map(|(_, page)| page).collect()
    }

    /// Everything one change away from `at`, by the place the change is made in. The keystone
    /// stays, and so does its tree. With no `spells` to choose from only runes change.
    pub fn near(&self, at: &Loadout, solo: &Solo, spells: Option<&[u32]>) -> Vec<(usize, Loadout)> {
        let mut out = Vec::new();
        let Some((tree, rows)) = at
            .keystone()
            .and_then(|id| self.tree(id))
            .and_then(|tree| Some((tree, self.0.get(&tree)?)))
        else {
            return out;
        };
        let mut push = |place: usize, change: &dyn Fn(&mut Loadout)| {
            let mut other = at.clone();
            change(&mut other);
            if other != *at {
                out.push((place, other));
            }
        };
        for (place, row) in rows.iter().enumerate().skip(1) {
            for &id in row {
                push(place, &|page| put(&mut page.runes, place, &[id]));
            }
        }
        for pair in self.pairs(tree, solo).into_iter().take(PAIRS) {
            push(4, &|page| put(&mut page.runes, 4, &pair));
        }
        let Some(spells) = spells else {
            return out;
        };
        for (place, row) in SHARD_ROWS.iter().enumerate() {
            for &id in row {
                push(5 + place, &|page| put(&mut page.shards, place, &[id]));
            }
        }
        for &id in spells {
            push(8, &|page| put(&mut page.spells, 1, &[id]));
        }
        out
    }
}

/// The first shard of each row, to begin with.
pub(super) fn any_shards() -> Vec<u32> {
    SHARD_ROWS.iter().map(|row| row[0]).collect()
}
