//! Everything one step works with, and the two ways damage leaves a fighter.

use super::aim::Aim;
use super::blow::Blow;
use super::board::Board;
use super::coef::Coef;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::heals::Abilities;
use super::inbox::{Grant, Inbox};
use super::landed::AllLanded;
use super::ledger::{Deed, Ledger};
use super::roster::Roster;
use super::shared::Waiting;
use super::smooth::Bounds;
use super::view::View;
use crate::model::payload::Hit;
use crate::model::slots::named;
use crate::outcome::Source;

pub(crate) struct Step<'a, L: Ledger> {
    pub roster: &'a Roster,
    pub board: &'a mut Board,
    pub view: &'a [View; MAX_UNITS],
    pub aim: &'a [Aim; MAX_UNITS],
    pub coef: &'a [Coef; MAX_UNITS],
    /// `waits::cover` of each fighter, and `View::helped` of each side together.
    pub cover: [f64; MAX_UNITS],
    pub helped: [f64; 2],
    pub inbox: &'a mut [Inbox; MAX_UNITS],
    pub grants: &'a mut Vec<Grant>,
    /// What allies share, given once everyone has acted.
    pub waiting: &'a mut Vec<Waiting>,
    /// Seconds of control each fighter applied.
    pub control: [f64; MAX_UNITS],
    /// Times each fighter slowed or immobilized an enemy, immobilized one, and aided an ally.
    pub impaired: [f64; MAX_UNITS],
    pub immobilized: [f64; MAX_UNITS],
    pub supported: [f64; MAX_UNITS],
    /// Basic attacks each fighter made and abilities it used by key.
    pub swings: [f64; MAX_UNITS],
    pub keys: [f64; MAX_UNITS],
    /// What the damage of each heals it by, beside what its attacks do.
    pub abilities: [Abilities; MAX_UNITS],
    /// Hits each fighter landed, if anyone asks.
    pub landed: AllLanded,
    /// Distance each fighter dashes towards each enemy, applied once all have acted.
    pub dash: [[f64; MAX_SIDE]; MAX_UNITS],
    /// Until which part of the step each fighter's health cannot be taken below the last sliver,
    /// and the damage that landed there meanwhile.
    pub undying: [f64; MAX_UNITS],
    pub shrugged: [f64; MAX_UNITS],
    /// Once all have acted, the health whoever is looked at is about to be taken to: what waits
    /// for a health line goes off then, and nothing else.
    pub heading: Option<f64>,
    /// Whether each side has someone within the enemy's reach: what heals and shields wait for.
    pub under_fire: [f64; 2],
    pub ledger: &'a mut L,
    pub dt: f64,
    /// Middle of the step.
    pub time: f64,
}

impl<L: Ledger> Step<'_, L> {
    /// `raw` damage of type `kind` from unit `i` on its enemy `k`, before anything multiplies it
    /// but what `empowered` tells of its source.
    #[inline]
    pub fn strike(&mut self, i: usize, k: usize, kind: usize, raw: f64, blow: Blow, by: Source) {
        let coef = &self.coef[i];
        let j = self.aim[i].first + k;
        let mut cut = if blow.attack { coef.attack[k] } else { 1.0 };
        let pressed = matches!(by, Source::Ability(_));
        if pressed {
            cut *= self.roster.units[j].defense.take_abilities;
        }
        let dealt = raw * coef.all[k][kind] * cut;
        if pressed {
            self.abilities[i].dealt += dealt;
        }
        if kind == 0 {
            self.abilities[i].stolen += dealt * blow.steals;
        }
        let blocked = (raw * coef.raised[k] - dealt).at_least(0.0);
        let local = self.roster.local(i);
        let inbox = &mut self.inbox[j];
        inbox.damage[local] += dealt;
        if blow.attack {
            inbox.attack_damage[local] += dealt;
        }
        if let Some(stays) = blow.stays {
            inbox.stays += dealt * stays[k];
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

    /// `strike`, of damage with critical strikes in it: what the defender cuts off those comes off
    /// first. `crit` is `Hit::crit`.
    #[inline]
    pub fn strike_critical(
        &mut self,
        i: usize,
        k: usize,
        kind: usize,
        (raw, crit): (f64, f64),
        blow: Blow,
        by: Source,
    ) {
        let j = self.aim[i].first + k;
        let off = raw * crit * (1.0 - self.roster.units[j].defense.take_crit);
        self.strike(i, k, kind, raw - off, blow, by);
        self.inbox[j].blocked += off;
    }

    /// What multiplies the damage of one ability of `i` alone. The same for every hit of it.
    fn empowered(&self, i: usize, by: Source) -> f64 {
        let Source::Ability(index) = by else {
            return 1.0;
        };
        let masks = self.roster.units[i].offense.empower.masks.iter();
        let own = masks.filter(|(mask, _)| named(*mask, index));
        own.map(|(_, more)| more).product()
    }

    /// What is left of hits sent before this step, or lasting since: they do not wait for whoever is
    /// out of reach to be back.
    pub fn caught(&self, i: usize, on: &mut [f64; MAX_SIDE]) {
        for (hit, caught) in on.iter_mut().zip(self.aim[i].caught) {
            *hit *= caught;
        }
    }

    /// Damage `hits` on every enemy, `on[k]` times on enemy `k`.
    pub fn volley(&mut self, i: usize, hits: &[Hit], on: &[f64; MAX_SIDE], blow: Blow, by: Source) {
        if hits.is_empty() {
            return;
        }
        let live = self.view[i].live();
        let (first, count) = (self.aim[i].first, self.aim[i].count);
        let empowered = self.empowered(i, by);
        for hit in hits {
            let user = hit.amount.user(&live);
            for (k, &times) in on.iter().enumerate().take(count) {
                if times > 0.0 {
                    let missing = self.view[first + k].missing;
                    let raw = hit.amount.on(user, first + k, missing) * times * empowered;
                    self.strike_critical(i, k, hit.kind, (raw, hit.crit), blow, by);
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
        let (board, views) = (&*self.board, self.view);
        let seen = super::coef::seen(self.roster, board, views, (i, j), distance, self.dt);
        for (source, share, when) in &unit.offense.amps {
            let holds = super::raise::holds_of(*when, usize::from(*source), &seen);
            let part = dealt * share * holds / amp.at_least(1.0e-9);
            own -= part;
            let source = Source::Effect(usize::from(*source));
            self.ledger.add(i, source, Deed::Damage, part);
        }
        own -= super::shred::explain(self, (i, j), kind, raw, dealt);
        self.ledger.add(i, by, Deed::Damage, own);
        let defense = &self.roster.units[j].defense;
        let mut resisted = blocked;
        for &(source, share) in &defense.cuts {
            let part = (dealt * share / (1.0 - share).at_least(0.05)).at_most(resisted);
            resisted -= part;
            let source = Source::Effect(usize::from(source));
            self.ledger.add(j, source, Deed::Mitigated, part);
        }
        self.ledger
            .add(j, Source::Defense, Deed::Mitigated, resisted);
    }
}
