//! The fight's modifiers as each fighter has them: boosts, cuts and tags, for as long as they last.

use super::smooth::{refreshed, Bounds};
use crate::input::BoostStat;
use crate::model::modifier::{Mod, ModStat};

/// Seconds and size of one of them that came on a fighter. Kept in a list, because each has room
/// for them all and only a few come in a step.
#[derive(Clone, Copy, Debug)]
struct Loan {
    at: usize,
    seconds: f64,
    size: f64,
    /// How much more there is room for, which can be less than came last time.
    room: f64,
}

pub(crate) struct Mods {
    /// How many the fight has.
    many: usize,
    /// Seconds left and size of each, one fighter after the other.
    held: Vec<(f64, f64)>,
    /// Those with any, as whose and which: a fight has dozens and a fighter a few at a time.
    active: Vec<(usize, usize)>,
    /// What came during the step, and what the picture of it was lent.
    came: Vec<Loan>,
    lent: Vec<Loan>,
    /// Of each tag, for how long there will still be someone with it, and who got it last. The time
    /// on each of them adds up to as much only while it is not on two at once.
    anyone: Vec<(f64, usize)>,
}

impl Mods {
    pub fn new(fighters: usize, many: usize) -> Self {
        Self {
            many,
            held: vec![(0.0, 0.0); fighters * many],
            active: Vec::with_capacity(32),
            came: Vec::with_capacity(32),
            lent: Vec::with_capacity(32),
            anyone: vec![(0.0, 0); many],
        }
    }

    /// All those of one fighter.
    #[inline]
    pub fn on(&self, who: usize) -> &[(f64, f64)] {
        &self.held[who * self.many..][..self.many]
    }

    /// Seconds for which someone will carry tag `id`, and one of their team.
    pub fn anyone(&self, id: usize) -> (f64, usize) {
        self.anyone[id]
    }

    /// Whose each of those in force is, which one, its seconds left and its size.
    #[inline]
    pub fn in_force(&self) -> impl Iterator<Item = (usize, usize, (f64, f64))> + '_ {
        let held = |&(who, id): &(usize, usize)| (who, id, self.held[who * self.many + id]);
        self.active.iter().map(held)
    }

    /// Puts `times` of one of `size` on a fighter during a step of `dt`.
    pub fn put(&mut self, (who, id): (usize, usize), of: &Mod, (size, times): (f64, f64), dt: f64) {
        let at = who * self.many + id;
        let held = &mut self.held[at];
        let had = *held;
        if had.0 == 0.0 {
            self.active.push((who, id));
        }
        if matches!(of.stat, ModStat::Tag(_)) {
            let left = self.anyone[id].0;
            self.anyone[id] = (refreshed(left, of.seconds, times, dt), who);
        }
        let (mut more, mut room) = (0.0, 0.0);
        if of.whole {
            let part = size * times.min(1.0);
            held.0 = of.seconds;
            held.1 = (had.1 + part).clamp(size.min(0.0), size.max(0.0));
            (more, room) = (held.1 - had.1, size - held.1);
        } else {
            held.0 = refreshed(had.0, of.seconds, times, dt);
            held.1 = size;
        }
        // Bonus health comes with the health to fill it, which nobody gives back.
        if of.stat != ModStat::Stat(BoostStat::Health) {
            self.came.push(Loan {
                at,
                seconds: held.0 - had.0,
                size: more,
                room,
            });
        }
    }

    /// Lends a step `whole` of the time that came in the last one, and `half` of what piles up.
    pub fn lend(&mut self, whole: f64, half: f64) {
        std::mem::swap(&mut self.came, &mut self.lent);
        for loan in &mut self.lent {
            loan.seconds *= whole;
            loan.size = (half * loan.size).clamp(loan.room.min(0.0), loan.room.max(0.0));
            let held = &mut self.held[loan.at];
            *held = (held.0 + loan.seconds, held.1 + loan.size);
        }
    }

    /// Lets `dt` seconds go by, and takes back what was lent.
    pub fn pass(&mut self, dt: f64) {
        for &(who, id) in &self.active {
            let left = &mut self.held[who * self.many + id].0;
            *left = (*left - dt).at_least(left.at_most(0.0));
        }
        for (left, _) in &mut self.anyone {
            *left = (*left - dt).at_least(0.0);
        }
        for loan in self.lent.drain(..) {
            let held = &mut self.held[loan.at];
            *held = (held.0 - loan.seconds, held.1 - loan.size);
        }
        let (held, many) = (&self.held, self.many);
        self.active
            .retain(|&(who, id)| held[who * many + id].0 != 0.0);
    }
}
