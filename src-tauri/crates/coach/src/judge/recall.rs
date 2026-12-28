//! Duels already run, so that whoever asks about match after match does not run the same one twice:
//! the simulator says the same of the same two every time. Only for copies of one `How`, as another
//! simulator would answer otherwise.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use combat::{Fighter, Scene};

/// Duels past so many are run and not kept: a fighter is thousands of bytes.
const MOST: usize = 12_000;

struct Fought {
    scene: Scene,
    finds: bool,
    mine: Fighter,
    theirs: Fighter,
    margin: f64,
}

#[derive(Default)]
struct Kept {
    count: usize,
    by_numbers: HashMap<u64, Vec<Fought>>,
}

/// Held by whoever asks about the matches of a champion: its duels are met from match to match.
/// Fights of more people are not met again.
#[derive(Clone, Default)]
pub struct Duels(Arc<Mutex<Kept>>);

/// A number that equal duels share; whether two are equal is then looked at in full.
fn numbers(two: [&Fighter; 2]) -> u64 {
    let mut hash = DefaultHasher::new();
    for one in two {
        let of = &one.stats;
        let told = [
            of.health,
            of.armor,
            of.magic_resist,
            of.bonus_attack_damage,
            of.ability_power,
            of.attack_speed,
            of.ability_haste,
            of.move_speed,
        ];
        told.iter().for_each(|one| one.to_bits().hash(&mut hash));
        (one.level, one.abilities.len(), one.effects.len()).hash(&mut hash);
    }
    hash.finish()
}

impl Duels {
    /// What `run` came to for this very duel, now or before. What it refuses is not kept.
    pub(super) fn recall<E>(
        &self,
        (scene, finds): (Scene, bool),
        [mine, theirs]: [&Fighter; 2],
        run: impl FnOnce() -> Result<f64, E>,
    ) -> Result<f64, E> {
        let number = numbers([mine, theirs]);
        let same = |one: &&Fought| {
            (one.scene, one.finds) == (scene, finds) && one.mine == *mine && one.theirs == *theirs
        };
        let found = self.0.lock().ok().and_then(|kept| {
            let near = kept.by_numbers.get(&number)?;
            near.iter().find(same).map(|one| one.margin)
        });
        if let Some(margin) = found {
            return Ok(margin);
        }
        let margin = run()?;
        if let Ok(mut kept) = self.0.lock() {
            if kept.count < MOST {
                kept.count += 1;
                kept.by_numbers.entry(number).or_default().push(Fought {
                    scene,
                    finds,
                    mine: mine.clone(),
                    theirs: theirs.clone(),
                    margin,
                });
            }
        }
        Ok(margin)
    }
}
