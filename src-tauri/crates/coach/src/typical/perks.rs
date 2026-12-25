//! The usual runes, shards and summoner spells of a champion: those that move its fights most,
//! as far as the game lets them be taken together.

use std::collections::BTreeMap;

use advisor::{scene_weights, Held, Lane, Scene, Situation};
use gamedata::gear::Gear;

use super::Build;
use crate::future::Perks;
use crate::judge::MatchJudge;

/// The fights the choice has to be good at: lanes are still fought, teams already meet.
const MINUTE: f64 = 14.0;
/// The game's three rows of stat shards, which the sheets do not tell.
const SHARD_ROWS: [[u32; 3]; 3] = [[5008, 5005, 5007], [5008, 5010, 5001], [5011, 5013, 5001]];
/// Nobody plays without Flash, for what it does outside of the fights simulated here.
const FLASH: u32 = 4;
/// The jungle's item needs it.
pub(crate) const SMITE: u32 = 11;

struct Trial<'a, 'b> {
    judge: &'a MatchJudge<'b>,
    held: Held,
    base: f64,
}

impl Trial<'_, '_> {
    /// What my fights are worth with these perks and my usual items.
    fn value(&self, perks: Perks) -> f64 {
        let me = self.judge.me.with_perks(perks);
        let weights = scene_weights(me.lane, 0.0, &Situation::default(), MINUTE);
        let stage = self.judge.stage(MINUTE);
        let margin = |scene: Scene| {
            stage.margin_as(&me, self.judge.book, &self.held, scene, combat::simulate)
        };
        let scenes = Scene::ALL.iter();
        scenes
            .map(|&scene| weights[scene.index()] * margin(scene))
            .sum()
    }

    fn gain(&self, perks: Perks) -> f64 {
        self.value(perks) - self.base
    }
}

/// The first of the best: ties go to the lower id, which is the order they come in.
fn best(all: impl Iterator<Item = (f64, u32)>) -> Option<(f64, u32)> {
    all.fold(None, |best: Option<(f64, u32)>, one| match best {
        Some(kept) if kept.0 >= one.0 => Some(kept),
        _ => Some(one),
    })
}

/// A page: a whole tree, and two rows of another one.
fn page(gear: &Gear, gains: &BTreeMap<u32, f64>) -> Vec<u32> {
    let row = |tree: u32, row: u8| {
        let mut ids: Vec<u32> = gear
            .runes
            .iter()
            .filter(|r| r.tree == tree && r.row == row)
            .map(|r| r.id)
            .collect();
        ids.sort_unstable();
        best(
            ids.into_iter()
                .map(|id| (gains.get(&id).copied().unwrap_or(0.0), id)),
        )
    };
    let mut trees: Vec<u32> = gear.runes.iter().map(|r| r.tree).collect();
    trees.sort_unstable();
    trees.dedup();
    let mut chosen: (f64, Vec<u32>) = (f64::NEG_INFINITY, Vec::new());
    for &first in &trees {
        for &second in trees.iter().filter(|&&t| t != first) {
            let main = (0..4).filter_map(|r| row(first, r));
            let mut side: Vec<(f64, u32)> = (1..4).filter_map(|r| row(second, r)).collect();
            side.sort_by(|a, b| b.0.total_cmp(&a.0));
            let all: Vec<(f64, u32)> = main.chain(side.into_iter().take(2)).collect();
            let sum: f64 = all.iter().map(|r| r.0).sum();
            if sum > chosen.0 {
                chosen = (sum, all.into_iter().map(|r| r.1).collect());
            }
        }
    }
    chosen.1
}

/// Fills in the runes, shards and spells of `build`, whose items are what `judge.me` buys.
pub(super) fn choose(judge: &MatchJudge, gear: &Gear, build: &mut Build) {
    let mut trial = Trial {
        judge,
        held: judge.me.held_at(judge.book, MINUTE),
        base: 0.0,
    };
    trial.base = trial.value(Perks::default());
    let runes = |id: u32| Perks {
        runes: vec![id],
        ..Perks::default()
    };
    let gains = gear.runes.iter().map(|r| (r.id, trial.gain(runes(r.id))));
    build.runes = page(gear, &gains.collect());
    let shard = |id: u32| {
        let shards = vec![id];
        (
            trial.gain(Perks {
                shards,
                ..Perks::default()
            }),
            id,
        )
    };
    let shards = SHARD_ROWS
        .iter()
        .filter_map(|row| best(row.iter().map(|&id| shard(id))));
    build.shards = shards.map(|(_, id)| id).collect();
    let taken = [FLASH, SMITE];
    let mut others: Vec<u32> = gear.spells.iter().map(|s| s.id).collect();
    others.sort_unstable();
    let spell = |id: u32| {
        let spells = vec![FLASH, id];
        (
            trial.gain(Perks {
                spells,
                ..Perks::default()
            }),
            id,
        )
    };
    let other = others.into_iter().filter(|id| !taken.contains(id));
    let second = match judge.me.lane {
        Lane::Jungle => Some(SMITE),
        _ => best(other.map(spell)).map(|(_, id)| id),
    };
    build.spells = [FLASH].into_iter().chain(second).collect();
}
