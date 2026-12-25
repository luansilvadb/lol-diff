//! Looking up what a piece names, in the sheet and in the game's records.

use gamedata::kit::{Ability, Formula, Hit, Slot};
use serde_json::Value as Json;

use super::piece::{At, Num, Take};
use crate::formula::{self, algebra, Context};
use crate::game::{same, Records, Spell};
use crate::sheet::Aim;

pub struct Sheet<'a, 'r> {
    pub records: Records<'r>,
    pub abilities: &'a mut Vec<Ability>,
}

/// The value name without the tooltip's factor or decimals.
pub fn base(source: &str) -> &str {
    let name = source.rsplit(':').next().unwrap_or(source);
    name.split(['*', '.']).next().unwrap_or(name)
}

/// A name may join values of the records: products ("SlowBase*AttackSpeedSlowMult") and sums
/// ("Least*0.5+Most*0.5"). A number alone is one the tooltip writes in words.
fn joined(name: &str, one: &dyn Fn(&str) -> Result<Formula, String>) -> Result<Formula, String> {
    let number = |text: &str| text.trim().parse::<f64>().ok();
    let product = |name: &str| {
        let mut parts = name.split('*');
        let first = parts.next().unwrap_or(name);
        let rest: Vec<&str> = parts.collect();
        if number(first).is_none() && rest.len() < 2 && rest.iter().all(|part| number(part).is_some()) {
            return one(name.trim());
        }
        let value = |part: &str| number(part).map_or_else(|| one(part.trim()), |n| Ok(algebra::constant(n)));
        rest.into_iter().try_fold(value(first)?, |whole, part| Ok(algebra::mul(whole, value(part)?)))
    };
    if !name.contains('+') {
        return product(name);
    }
    name.split('+').try_fold(Formula::default(), |sum, part| Ok(algebra::add(sum, product(part)?)))
}

pub fn key(at: At) -> Option<Slot> {
    Some(match at {
        "P" => Slot::P,
        "Q" => Slot::Q,
        "W" => Slot::W,
        "E" => Slot::E,
        "R" => Slot::R,
        _ => return None,
    })
}

/// "Rhaast/Q" is what Q becomes in that form.
fn in_form(ability: &Ability, at: At) -> bool {
    at.split_once('/')
        .is_some_and(|(form, slot)| ability.form.as_deref() == Some(form) && key(slot) == Some(ability.slot))
}

impl<'r> Sheet<'_, 'r> {
    pub fn index(&self, at: At) -> Result<usize, String> {
        let found = self.abilities.iter().position(|a| match key(at) {
            Some(slot) => a.slot == slot && a.form.is_none(),
            None => same(&a.spell, at) || in_form(a, at),
        });
        found.ok_or_else(|| format!("no ability {at}"))
    }

    /// The record of a key, or of a spell of the champion's.
    fn spell(&self, at: At) -> Option<Spell<'r>> {
        match self.index(at) {
            Ok(i) => self.abilities.get(i).and_then(|a| self.records.named(&a.spell)),
            Err(_) => self.records.named(at),
        }
    }

    /// The formula a tooltip would show for `name` of the records of `at`, per rank.
    pub fn formula(&self, at: At, name: &str) -> Result<Formula, String> {
        let spell = self.spell(at).ok_or_else(|| format!("no spell {at}"))?;
        let family = self.records.family(spell);
        let ranks = self.index(at).ok().and_then(|i| self.abilities.get(i)).map_or(5, |a| a.ranks);
        let ctx = Context { records: self.records, family: &family, ranks };
        joined(name, &|one| formula::shown(&ctx, one).map(|c| c.formula))
    }

    /// A plain number: the value of a formula that depends on nothing but the rank, at rank 1.
    pub fn number(&self, num: Num) -> Result<f64, String> {
        let plain = |at, name| {
            let found = self.formula(at, name)?;
            let ranks = algebra::by_rank(&found).and_then(|values| values.first().copied());
            ranks.ok_or_else(|| format!("{name} of {at} is not a plain number"))
        };
        match num {
            Num::Of(at, name) => plain(at, name),
            Num::Past(at, name) => Ok(plain(at, name)? + 1.0),
            Num::Multiple(at, name, times) => Ok(plain(at, name)? * f64::from(times)),
            Num::Said(n) => Ok(f64::from(n)),
            Num::Hundredths(n) => Ok(algebra::round(f64::from(n) / 100.0)),
            Num::Rest(at, name) => Ok(algebra::round(1.0 - plain(at, name)?)),
            Num::Beyond(at, name) => Ok(algebra::round(plain(at, name)? - 1.0)),
            Num::Percent(at, name) => Ok(algebra::round(plain(at, name)? / 100.0)),
            Num::Inverse(at, name) => Ok(1.0 / plain(at, name)?.max(f64::EPSILON)),
            Num::Ratio(at, over, under) => Ok(algebra::round(plain(at, over)? / plain(at, under)?.max(f64::EPSILON))),
            Num::Charges(at) => {
                let found = self.abilities.get(self.index(at)?).and_then(|a| a.charges.as_ref());
                found.map(|c| f64::from(c.max)).ok_or_else(|| format!("{at} has no charges"))
            }
            Num::Cast(at) => {
                let found = self.spell(at).and_then(|spell| spell.number("mCastTime"));
                found.map(algebra::round).ok_or_else(|| format!("no cast time in {at}"))
            }
            Num::Casts(first, more, next) => {
                let times = |at| self.number(Num::Cast(at));
                Ok(algebra::round(times(first)? + f64::from(more) * times(next)?))
            }
            Num::Channel(at) => {
                let found = self.spell(at).and_then(|s| s.field("mChannelDuration")?.as_array()?.first()?.as_f64());
                found.map(algebra::round).ok_or_else(|| format!("no channel in {at}"))
            }
            Num::Wait(spell) => {
                let held =
                    self.records.named(spell).and_then(|s| s.field("cooldownTime")?.as_array()?.first()?.as_f64());
                held.map(algebra::round).ok_or_else(|| format!("no cooldown in {spell}"))
            }
            Num::Reach(at) => {
                let found = match self.index(at) {
                    Ok(i) => self.abilities.get(i).and_then(|a| a.range),
                    Err(_) => self.records.named(at).and_then(crate::sheet::range),
                };
                found.ok_or_else(|| format!("no range in {at}"))
            }
            Num::Width(at) => {
                let found = match self.index(at) {
                    Ok(i) => self.abilities.get(i).and_then(|a| a.width),
                    Err(_) => self.records.named(at).and_then(|spell| Aim::of(&self.records, spell).width),
                };
                found.ok_or_else(|| format!("no width in {at}"))
            }
            Num::Flight(spell) => {
                let found = self.records.named(spell).and_then(|s| {
                    s.field("mMissileSpec")?.get("movementComponent")?.get("mTravelTime").and_then(Json::as_f64)
                });
                found.map(algebra::round).ok_or_else(|| format!("no flight time in {spell}"))
            }
        }
    }

    pub fn hits(&self, take: Take) -> Result<Vec<Hit>, String> {
        let Take(at, name) = take;
        let ability = self.abilities.get(self.index(at)?);
        let named = ability.into_iter().flat_map(|a| a.hits.iter().map(move |hit| (a, hit)));
        let named = named.filter(|(_, hit)| base(&hit.source) == name);
        let found: Vec<Hit> = named.map(|(of, hit)| super::whose::lent(&self.records, of, hit)).collect();
        if found.is_empty() {
            return Err(format!("no hit {name} in {at}"));
        }
        Ok(found)
    }

    /// A piece now says how the ability works: that part is no longer missing.
    pub fn covered(&mut self, at: At) {
        if let Some(ability) = self.index(at).ok().and_then(|i| self.abilities.get_mut(i)) {
            ability.unresolved.retain(|u| u.what != "mechanic" && u.what != "trigger");
        }
    }

    pub fn remove(&mut self, take: Take) {
        self.covered(take.0);
        let Take(at, name) = take;
        if let Some(ability) = self.index(at).ok().and_then(|i| self.abilities.get_mut(i)) {
            ability.hits.retain(|h| base(&h.source) != name);
        }
    }
}
