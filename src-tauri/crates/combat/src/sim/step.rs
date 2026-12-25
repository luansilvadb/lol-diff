//! Everything one step works with, and the two ways damage leaves a fighter.

use super::aim::Aim;
use super::blow::Blow;
use super::board::Board;
use super::coef::Coef;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::inbox::{Grant, Inbox};
use super::ledger::{Deed, Ledger};
use super::roster::Roster;
use super::shared::Waiting;
use super::view::View;
use crate::model::payload::Hit;
use crate::outcome::Source;

pub(crate) struct Step<'a, L: Ledger> {
    pub roster: &'a Roster,
    pub board: &'a mut Board,
    pub view: [View; MAX_UNITS],
    pub aim: [Aim; MAX_UNITS],
    pub coef: [Coef; MAX_UNITS],
    pub inbox: [Inbox; MAX_UNITS],
    pub grants: &'a mut Vec<Grant>,
    /// Heals and shields that allies share, given once everyone has acted.
    pub waiting: &'a mut Vec<Waiting>,
    /// Seconds of control each fighter applied.
    pub control: [f64; MAX_UNITS],
    /// Times each fighter slowed or immobilized an enemy, immobilized one, and aided an ally.
    pub impaired: [f64; MAX_UNITS],
    pub immobilized: [f64; MAX_UNITS],
    pub supported: [f64; MAX_UNITS],
    /// Distance each fighter dashes towards each enemy, applied once all have acted.
    pub dash: [[f64; MAX_SIDE]; MAX_UNITS],
    /// Whether each side has someone within the enemy's reach: what heals and shields wait for.
    pub under_fire: [f64; 2],
    pub ledger: &'a mut L,
    pub dt: f64,
    /// Middle of the step.
    pub time: f64,
}

impl<L: Ledger> Step<'_, L> {
    /// `raw` damage of type `kind` from unit `i` on its enemy `k`, before anything multiplies it.
    #[inline]
    pub fn strike(&mut self, i: usize, k: usize, kind: usize, raw: f64, blow: Blow, by: Source) {
        let coef = &self.coef[i];
        let j = self.aim[i].first + k;
        let mut cut = if blow.attack { coef.attack[k] } else { 1.0 };
        if let Source::Ability(index) = by {
            cut *= self.roster.units[j].defense.take_abilities;
            for &(mask, more) in &self.roster.units[i].offense.empower.masks {
                if index < 16 && mask & (1 << index) != 0 {
                    cut *= more;
                }
            }
        }
        let dealt = raw * coef.all[k][kind] * cut;
        let blocked = (raw * coef.raised[k] - dealt).max(0.0);
        let local = self.roster.local(i);
        let inbox = &mut self.inbox[j];
        inbox.damage[local] += dealt;
        if blow.attack {
            inbox.attack_damage[local] += dealt;
        }
        if blow.stays {
            inbox.stays += dealt;
        }
        if kind == 1 {
            inbox.magic += dealt;
        }
        // Negative resistances amplify instead; that is no one's prevention.
        inbox.blocked += blocked;
        if L::ACTIVE {
            self.explain(i, k, kind, raw, dealt, blocked, by);
        }
    }

    /// Damage `hits` on every enemy, `on[k]` times on enemy `k`.
    pub fn volley(&mut self, i: usize, hits: &[Hit], on: &[f64; MAX_SIDE], blow: Blow, by: Source) {
        if hits.is_empty() {
            return;
        }
        let live = self.view[i].live();
        let Aim { first, count, .. } = self.aim[i];
        for hit in hits {
            let user = hit.amount.user(&live);
            for (k, &times) in on.iter().enumerate().take(count) {
                if times > 0.0 {
                    let missing = self.view[first + k].missing;
                    let raw = hit.amount.on(user, first + k, missing) * times;
                    self.strike(i, k, hit.kind, raw, blow, by);
                }
            }
        }
    }

    /// Credits the damage to what dealt it and what was removed to what removed it. An amplifier
    /// and a shred get the part of the damage they added.
    #[allow(clippy::too_many_arguments)]
    fn explain(
        &mut self,
        i: usize,
        k: usize,
        kind: usize,
        raw: f64,
        dealt: f64,
        blocked: f64,
        by: Source,
    ) {
        let unit = &self.roster.units[i];
        let j = self.aim[i].first + k;
        let mut own = dealt;
        let amp = self.coef[i].raised[k] * (1.0 - unit.offense.execute) / self.view[i].out;
        let distance = self.aim[i].distance[k];
        let state = &self.board.state;
        let seen = super::coef::seen(self.roster, state, &self.view, (i, j), distance, self.time);
        for (source, share, when) in &unit.offense.amps {
            let holds = super::coef::holds(*when, &seen);
            let part = dealt * share * holds / amp.max(1.0e-9);
            own -= part;
            let source = Source::Effect(usize::from(*source));
            self.ledger.add(i, source, Deed::Damage, part);
        }
        own -= self.shred_part(i, j, kind, raw, dealt);
        self.ledger.add(i, by, Deed::Damage, own);
        let defense = &self.roster.units[j].defense;
        let mut resisted = blocked;
        for &(source, share) in &defense.cuts {
            let part = (dealt * share / (1.0 - share).max(0.05)).min(resisted);
            resisted -= part;
            let source = Source::Effect(usize::from(source));
            self.ledger.add(j, source, Deed::Mitigated, part);
        }
        self.ledger
            .add(j, Source::Defense, Deed::Mitigated, resisted);
    }

    fn shred_part(&mut self, i: usize, j: usize, kind: usize, raw: f64, dealt: f64) -> f64 {
        let unit = &self.roster.units[i];
        let (armor, magic, max) = unit.offense.shred;
        let cut = [armor, magic, 0.0][kind];
        if max <= 0.0 || cut <= 0.0 || raw <= 0.0 {
            return 0.0;
        }
        let stats = &self.roster.units[j].stats;
        let resist = [stats.armor, stats.magic_resist, 0.0][kind];
        let stacks = self.board.state[j].shred[self.roster.local(i)];
        let left = (1.0 - cut * stacks).max(0.0);
        let through = |r: f64| crate::rules::mitigation::multiplier(r);
        let part = dealt * (1.0 - through(resist) / through(resist * left)).max(0.0);
        let source = Source::Effect(usize::from(unit.offense.shred_source));
        self.ledger.add(i, source, Deed::Damage, part);
        part
    }
}
