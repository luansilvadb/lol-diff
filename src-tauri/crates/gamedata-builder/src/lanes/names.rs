//! The names of lanes.json as the ids of this patch.

use std::collections::{BTreeSet, HashMap};

use gamedata::{LaneStart, OrderedMap, Shares};

use super::KeptLane;
use crate::assemble::Records;

pub(super) struct Names<'a> {
    items: HashMap<&'a str, u32>,
    runes: HashMap<&'a str, u32>,
    shards: Vec<u32>,
    spells: HashMap<&'a str, u32>,
    gone: BTreeSet<String>,
}

// Two items of one name are the same thing in two states: the first is the one sold first.
fn index<'a>(all: impl Iterator<Item = (&'a String, u32)>) -> HashMap<&'a str, u32> {
    let mut index = HashMap::new();
    for (name, id) in all {
        index.entry(name.as_str()).or_insert(id);
    }
    index
}

impl<'a> Names<'a> {
    pub fn new(records: &Records<'a>) -> Names<'a> {
        let runes = records.runes.trees.iter().flat_map(|tree| tree.slots.iter().flatten());
        Names {
            items: index(records.items.iter().map(|item| (&item.name_en, item.id))),
            runes: index(runes.map(|rune| (&rune.name_en, rune.id))),
            shards: records.runes.shards.iter().map(|shard| shard.id).collect(),
            spells: index(records.summoners.iter().map(|spell| (&spell.name_en, spell.id))),
            gone: BTreeSet::new(),
        }
    }

    fn shares(&mut self, kept: &OrderedMap<f64>) -> Shares {
        let mut shares = Shares::new();
        for (name, share) in kept {
            match self.items.get(name.as_str()) {
                Some(id) => shares.push((*id, *share)),
                None => {
                    self.gone.insert(name.clone());
                }
            }
        }
        shares
    }

    /// Empty as soon as one of them is gone: half a page is none.
    fn all(names: &[String], index: &HashMap<&str, u32>, gone: &mut BTreeSet<String>) -> Vec<u32> {
        let lost = names.iter().filter(|name| !index.contains_key(name.as_str()));
        gone.extend(lost.cloned());
        names.iter().map(|name| index.get(name.as_str()).copied()).collect::<Option<_>>().unwrap_or_default()
    }

    /// What is gone is left empty, or 0 for the starting item.
    pub fn start(&mut self, kept: &KeptLane) -> LaneStart {
        let shards_stay = kept.shards.iter().all(|shard| self.shards.contains(shard));
        LaneStart {
            boots: self.shares(&kept.boots),
            first: self.shares(&kept.first),
            later: self.shares(&kept.later),
            runes: Names::all(&kept.runes, &self.runes, &mut self.gone),
            shards: if shards_stay { kept.shards.clone() } else { Vec::new() },
            spells: Names::all(&kept.spells, &self.spells, &mut self.gone),
            skills: kept.skills.clone(),
            start: Names::all(std::slice::from_ref(&kept.start), &self.items, &mut self.gone).first().copied().unwrap_or_default(),
            boots_after: kept.boots_after,
        }
    }

    pub fn gone(&self) -> Vec<String> {
        self.gone.iter().cloned().collect()
    }
}
