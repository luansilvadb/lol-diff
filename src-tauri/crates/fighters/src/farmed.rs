//! Stacks that come of killing troops with a key: the sooner it is back, the more of them fall to
//! it instead of to an attack or to somebody else.

use gamedata::kit::{Kit, Slot};

use crate::context::Final;
use crate::who::Who;

/// Troops someone in a lane kills in a minute, and so the most that can fall to one key. Measured in
/// 2,500 matches of patch 16.24 with those who farm this way: 7.1 to 8.4 until minute 25. Haste does
/// not bring more of them: with the same gold, level and troops before, ten points of it went with
/// between 0.1 fewer and 0.2 more a minute, each ±0.2.
const TROOPS: f64 = 7.5;

/// The match is followed in this many parts.
const PARTS: usize = 8;

/// How an ordinary player farms with a key.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Habit {
    pub slot: Slot,
    /// Stacks a minute that come of troops killed with it.
    pub per_minute: f64,
    /// Stacks from each of them, one in twelve being a siege minion.
    pub each: f64,
    /// Level, and haste of the key, at 15 and at 30 minutes, as measured in the same matches.
    pub usual: [(f64, f64); 2],
}

/// The stacks of one person, for whatever haste the items turn out to give.
#[derive(Clone, Debug)]
pub(crate) struct Farmed {
    pub name: &'static str,
    /// What an ordinary player has by now.
    usual: f64,
    /// What all the troops of one part of the match would give.
    troops: f64,
    /// Logarithm of the share of them that an ordinary player does not kill with the key.
    missed: f64,
    /// For each part, how fast the key is for each point of (100 + haste), one being an ordinary
    /// player's, and the share of the haste of now that was there by then.
    parts: [(f64, f64); PARTS],
}

impl Farmed {
    /// `usual` stacks have come since minute `from`. `None` when the kit has no such key.
    pub fn new(name: &'static str, usual: f64, from: f64, habit: &Habit, who: &Who, kit: &Kit) -> Option<Farmed> {
        let sheet = kit.abilities.iter().find(|key| key.slot == habit.slot && !key.cooldown.is_empty())?;
        let minutes = (who.minute - from).max(0.0) / PARTS as f64;
        let (level, haste) = at(habit, who.minute);
        // Someone ahead or behind by now has been so all along.
        let ahead = f64::from(who.level.saturating_sub(1)) / (level - 1.0).max(0.1);
        let learned = f64::from(who.rank(habit.slot));
        let part = |n: usize| {
            let (level, had) = at(habit, from + minutes * (n as f64 + 0.5));
            let mine = rank(1.0 + (level - 1.0) * ahead).min(learned);
            let quicker = wait(&sheet.cooldown, rank(level)) / wait(&sheet.cooldown, mine);
            let pace = if mine < 1.0 { 0.0 } else { quicker / (100.0 + had) };
            (pace, had / haste.max(0.1))
        };
        Some(Farmed {
            name,
            usual,
            troops: TROOPS * habit.each * minutes,
            missed: (1.0 - habit.per_minute / (TROOPS * habit.each)).max(0.01).ln(),
            parts: std::array::from_fn(part),
        })
    }

    /// Nobody tells when each item came, so the haste of now is taken to have come little by little,
    /// as it does to an ordinary player.
    pub fn count(&self, known: &Final) -> f64 {
        let haste = known.stats.ability_haste + known.basic_haste;
        let usual = self.missed.exp();
        // A troop gets away as many times over as the key would have been back.
        let more = |&(pace, had): &(f64, f64)| usual - (self.missed * pace * (100.0 + haste * had)).exp();
        let count = self.usual + self.troops * self.parts.iter().map(more).sum::<f64>();
        // The last figures of a sum are no stack more or less.
        (count + 1e-6).max(0.0).floor()
    }
}

/// Level and haste of an ordinary player at `minute`.
fn at(habit: &Habit, minute: f64) -> (f64, f64) {
    let [half, late] = habit.usual;
    let along = |from: (f64, f64), to: (f64, f64), part: f64| {
        let part = part.clamp(0.0, 1.0);
        (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part)
    };
    if minute < 15.0 {
        along((1.0, 0.0), half, minute / 15.0)
    } else {
        along(half, late, minute / 15.0 - 1.0)
    }
}

/// Points in the key that is finished first: one every other level.
fn rank(level: f64) -> f64 {
    ((level + 1.0) / 2.0).clamp(1.0, 5.0)
}

/// Seconds the key takes to come back, going evenly from one rank to the next.
fn wait(cooldown: &[f64], rank: f64) -> f64 {
    let of = |rank: f64| cooldown.get(rank as usize - 1).or(cooldown.last()).copied().unwrap_or(1.0);
    let rank = rank.max(1.0);
    let (below, above) = (of(rank.floor()), of(rank.ceil()));
    (below + (above - below) * rank.fract()).max(0.1)
}
