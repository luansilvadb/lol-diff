//! `Formula` to `Amount`, for one user against everyone who could receive it.

use super::amount::Amount;
use super::payload::{critical_share, Hit};
use super::sanitize::{coef, number, share};
use super::stat_value::{value, Value};
use crate::input::{ControlKind, Crowd, Formula, Scope, Stat, Stats, Strike, Term};
use crate::sim::constants::MAX_UNITS;

/// Controls and slows, sanitized.
#[derive(Clone, Debug, Default)]
pub(crate) struct Snare {
    pub controls: Vec<(ControlKind, f64)>,
    /// Share and seconds.
    pub slows: Vec<(f64, f64)>,
}

/// What a formula is lowered against: the user and every unit of the fight.
pub(crate) struct Against<'a> {
    pub user: usize,
    pub level: u8,
    pub stats: &'a [Stats],
    /// Seconds that go by for each one that somebody spends fighting.
    pub stretch: f64,
}

impl Against<'_> {
    pub fn own(&self) -> &Stats {
        &self.stats[self.user]
    }

    /// Seconds of fighting over which something that lasts `seconds` is felt: it runs out by the
    /// clock, as cooldowns come back by it, or in a large fight it would never be over.
    pub fn felt(&self, seconds: f64) -> f64 {
        seconds / self.stretch
    }

    pub fn amount(&self, formula: &Formula) -> Amount {
        let level = f64::from(self.level.max(1) - 1);
        let mut out = Amount {
            base: coef(formula.flat) + coef(formula.per_level) * level,
            per_stack: coef(formula.per_stack),
            ..Amount::default()
        };
        for term in &formula.terms {
            self.term(term, &mut out);
        }
        if formula.floor.is_some() || formula.ceiling.is_some() {
            let floor = formula.floor.map_or(0.0, coef).max(0.0);
            let ceiling = formula.ceiling.map_or(f64::MAX, coef);
            out.bounds = Some((floor, ceiling.max(floor)));
        }
        out
    }

    /// Typed amounts with the average of their critical strikes already in.
    pub fn snare(&self, crowd: &Crowd) -> Snare {
        Snare {
            controls: crowd
                .controls
                .iter()
                .map(|c| (c.kind, self.felt(number(c.seconds, 0.0, 60.0))))
                .collect(),
            slows: crowd
                .slows
                .iter()
                .map(|s| (share(s.share), self.felt(number(s.seconds, 0.0, 60.0))))
                .collect(),
        }
    }

    pub fn hits(&self, strikes: &[Strike]) -> Vec<Hit> {
        let stats = self.own();
        let critical = 1.0 + stats.crit_chance * (stats.crit_damage - 1.0);
        let share = critical_share(stats.crit_chance, stats.crit_damage, stats.even_crits);
        strikes
            .iter()
            .map(|strike| {
                let times = if strike.crit { critical } else { 1.0 };
                Hit {
                    kind: strike.kind as usize,
                    amount: self.amount(&strike.damage).scaled(times),
                    crit: if strike.crit { share } else { 0.0 },
                }
            })
            .collect()
    }

    /// Adds `coef × first × second`. When both factors move during the fight, the second is held
    /// at its starting value: no sheet multiplies two moving stats.
    fn term(&self, term: &Term, out: &mut Amount) {
        let first = (term.stat, term.scope, term.target);
        let second = term.times;
        let c = coef(term.coef);
        let moves = |f: (Stat, Scope, bool)| {
            let v = value(&self.stats[self.user], f.0, f.1);
            v.missing != 0.0 || v.dealt != 0.0 || (!f.2 && (v.per_ad != 0.0 || v.per_ap != 0.0))
        };
        let (moving, still) = match second {
            Some(other) if !moves(first) && moves(other) => (other, Some(first)),
            other => (first, other),
        };
        if moving.2 {
            for k in 0..self.stats.len().min(MAX_UNITS) {
                let scale = c * still.map_or(1.0, |f| self.fixed(f, k));
                let v = value(&self.stats[k], moving.0, moving.1);
                out.fixed[k] += scale * v.fixed;
                out.slope[k] += scale * v.missing;
            }
        } else {
            let v: Value = value(self.own(), moving.0, moving.1);
            match still {
                // A receiver factor beside a user one: the product differs by receiver.
                Some(f) if f.2 => {
                    for (k, slot) in out.fixed.iter_mut().enumerate().take(self.stats.len()) {
                        *slot += c * v.fixed * self.fixed(f, k);
                    }
                }
                still => {
                    let scale = c * still.map_or(1.0, |f| self.fixed(f, self.user));
                    out.base += scale * v.fixed;
                    out.own_missing += scale * v.missing;
                    out.per_ad += scale * v.per_ad;
                    out.per_ap += scale * v.per_ap;
                    out.of_dealt += scale * v.dealt;
                }
            }
        }
    }

    /// The starting value of a factor, read off the user or off unit `k`.
    fn fixed(&self, factor: (Stat, Scope, bool), k: usize) -> f64 {
        let who = if factor.2 { k } else { self.user };
        value(&self.stats[who], factor.0, factor.1).fixed
    }
}
