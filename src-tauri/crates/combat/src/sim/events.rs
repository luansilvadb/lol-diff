use super::constants::{MAX_CASTS, MAX_SIDE};
use crate::input::Counted;
use crate::model::cast::Cast;
use crate::model::slots::Slots;

/// What one fighter did during the step, which its counting effects react to.
#[derive(Clone, Copy, Default)]
pub(crate) struct Events {
    /// Attacks landed on each enemy, and their sum.
    pub attacks: [f64; MAX_SIDE],
    pub swings: f64,
    /// Those of them made with a second attack.
    pub second: f64,
    /// Times on-hit effects were applied again by attacks and by units.
    pub again: [f64; MAX_SIDE],
    /// The same by what went off alone. It fills what counts hits and sets nothing off, or an
    /// effect that strikes on every hit would feed itself.
    pub alone: [f64; MAX_SIDE],
    /// The same by each ability, which counts as one hit even if it applies them in part.
    pub struck: [[f64; MAX_SIDE]; MAX_CASTS],
    /// Casts landed on each enemy, by ability.
    pub casts: [[f64; MAX_SIDE]; MAX_CASTS],
    /// How much of those landed on each enemy carrying the tag that ability looks for.
    pub bearing: [[f64; MAX_SIDE]; MAX_CASTS],
    /// Those that do something to whom they land on, by enemy, and each once however many it got.
    pub hits: [f64; MAX_SIDE],
    pub hitting: f64,
    /// Casts made, by ability, and their sum.
    pub used: [f64; MAX_CASTS],
    pub cast_count: f64,
    /// The slots with anything in them.
    pub wrote: Slots,
}

impl Events {
    /// Forgets everything.
    pub fn clear(&mut self) {
        self.attacks = [0.0; MAX_SIDE];
        self.again = [0.0; MAX_SIDE];
        self.alone = [0.0; MAX_SIDE];
        self.hits = [0.0; MAX_SIDE];
        (self.swings, self.cast_count, self.hitting) = (0.0, 0.0, 0.0);
        self.second = 0.0;
        for c in std::mem::take(&mut self.wrote).each() {
            self.casts[c] = [0.0; MAX_SIDE];
            self.struck[c] = [0.0; MAX_SIDE];
            self.bearing[c] = [0.0; MAX_SIDE];
            self.used[c] = 0.0;
        }
    }

    /// `times` casts of slot `c`, `on[k]` landing on enemy `k` each time.
    pub fn cast(&mut self, c: usize, times: f64, on: &[f64; MAX_SIDE]) {
        self.wrote.add(c);
        for (landed, hit) in self.casts[c].iter_mut().zip(on) {
            *landed += hit * times;
        }
    }

    /// Hits of the on-hit effects that slot `c` applied.
    pub fn strike(&mut self, c: usize, hits: &[f64; MAX_SIDE]) {
        self.wrote.add(c);
        for (struck, hits) in self.struck[c].iter_mut().zip(hits) {
            *struck += hits;
        }
    }

    /// The counted events, by the enemy they landed on.
    pub fn each(&self, counted: Counted) -> [f64; MAX_SIDE] {
        let mut sum = self.setting_off(counted);
        if counted.attacks {
            sum.iter_mut()
                .zip(self.alone)
                .for_each(|(sum, on)| *sum += on);
        }
        sum
    }

    /// The counted events, a use of an ability or an attack at most once however many it landed.
    pub fn landed_once(&self, counted: Counted) -> [f64; MAX_SIDE] {
        let mut on = [0.0; MAX_SIDE];
        if counted.attacks {
            add_once(&mut on, &self.attacks, self.swings);
        }
        for c in self.wrote.each() {
            if counted.abilities & (1 << c) != 0 {
                add_once(&mut on, &self.casts[c], self.used[c]);
            }
        }
        on
    }

    /// How surely one use of what `counted` names, an attack or a cast, gets to each enemy: the
    /// most that any of them does. `again` are the on-hit effects applied once more that set it
    /// off too: units may leave no attack of the holder's, and they are all there is to go by.
    pub fn reached(
        &self,
        counted: Counted,
        again: &[f64; MAX_SIDE],
        casts: &[Cast],
    ) -> [f64; MAX_SIDE] {
        let mut most = [0.0; MAX_SIDE];
        if counted.attacks {
            let blows: [f64; MAX_SIDE] = std::array::from_fn(|k| self.attacks[k] + again[k]);
            // All of them make one use, or a blow that applies twice would reach two enemies.
            surest(&mut most, &blows, 0.0);
        }
        for c in self.wrote.each() {
            if counted.abilities & (1 << c) != 0 {
                surest(&mut most, &self.casts[c], self.used[c]);
            } else if counted.attacks {
                // Applying them more than once a use gets it to nobody else.
                let share = casts[c].channel.map_or(casts[c].on_hit, |channel| channel.on_hit);
                surest(&mut most, &self.struck[c], self.used[c] * share.max(1.0));
            }
        }
        most
    }

    /// The same where a use of some abilities counts for as many as `times` says.
    #[inline]
    pub fn counting(&self, counted: Counted, times: &[(u8, f64)]) -> [f64; MAX_SIDE] {
        let mut sum = self.each(counted);
        for (c, times) in times.iter().map(|&(c, times)| (usize::from(c), times)) {
            if counted.abilities & (1 << c) != 0 {
                let more = self.casts[c].iter().map(|on| on * (times - 1.0));
                sum.iter_mut()
                    .zip(more)
                    .for_each(|(sum, more)| *sum += more);
            }
        }
        sum
    }

    /// Takes `off` of each attack back out of what `counted` gave.
    pub fn lighten(&self, counted: Counted, off: f64, landed: &mut [f64; MAX_SIDE]) {
        if counted.attacks {
            for (k, landed) in landed.iter_mut().enumerate() {
                *landed -= off * (self.attacks[k] + self.again[k] + self.alone[k]);
            }
        }
    }

    /// Uses of the abilities in the mask, or of any for 0.
    #[inline]
    pub fn uses(&self, abilities: u16) -> f64 {
        if abilities == 0 {
            return self.cast_count;
        }
        let named = self.wrote.each().filter(|c| abilities & (1 << c) != 0);
        named.map(|c| self.used[c]).sum()
    }

    /// Those of them that can set an effect off.
    pub fn setting_off(&self, counted: Counted) -> [f64; MAX_SIDE] {
        let mut sum = [0.0; MAX_SIDE];
        let mut add =
            |on: &[f64; MAX_SIDE]| sum.iter_mut().zip(on).for_each(|(sum, on)| *sum += on);
        if counted.attacks {
            add(&self.attacks);
            add(&self.again);
        }
        for c in self.wrote.each() {
            if counted.abilities & (1 << c) != 0 {
                add(&self.casts[c]);
            } else if counted.attacks {
                // One that counts for itself is not counted once more for its on-hit effects.
                add(&self.struck[c]);
            }
        }
        sum
    }
}

/// What one use splits among several adds up to one of it; what it gets to on each is its own.
fn surest(most: &mut [f64; MAX_SIDE], landed: &[f64; MAX_SIDE], uses: f64) {
    let total: f64 = landed.iter().sum();
    let one = if uses > 0.0 { total.min(uses) } else { total };
    if one > 0.0 {
        for (most, hits) in most.iter_mut().zip(landed) {
            *most = most.max((hits / one).min(1.0));
        }
    }
}

fn add_once(on: &mut [f64; MAX_SIDE], landed: &[f64; MAX_SIDE], uses: f64) {
    let total: f64 = landed.iter().sum();
    if total <= 0.0 {
        return;
    }
    let count = total.min(uses);
    for (target, hits) in on.iter_mut().zip(landed) {
        *target += hits * count / total;
    }
}
