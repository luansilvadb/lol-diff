//! Looking up what a piece names, in the sheet and in the game's records.

use gamedata::kit::{Ability, Formula, Hit, Slot};
use serde_json::Value as Json;

use super::piece::{At, Num, Take};
use crate::formula::{self, algebra, Context};
use crate::game::{same, Records};

pub struct Sheet<'a, 'r> {
    pub records: Records<'r>,
    pub abilities: &'a mut Vec<Ability>,
}

/// The value name without the tooltip's factor or decimals.
pub fn base(source: &str) -> &str {
    let name = source.rsplit(':').next().unwrap_or(source);
    name.split(['*', '.']).next().unwrap_or(name)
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

impl Sheet<'_, '_> {
    pub fn index(&self, at: At) -> Result<usize, String> {
        let found = self.abilities.iter().position(|a| match key(at) {
            Some(slot) => a.slot == slot && a.form.is_none(),
            None => same(&a.spell, at),
        });
        found.ok_or_else(|| format!("no ability {at}"))
    }

    /// The formula a tooltip would show for `name` of the records of `at`, per rank.
    pub fn formula(&self, at: At, name: &str) -> Result<Formula, String> {
        let spell = match self.index(at) {
            Ok(i) => self.abilities.get(i).and_then(|a| self.records.named(&a.spell)),
            Err(_) => self.records.named(at),
        };
        let spell = spell.ok_or_else(|| format!("no spell {at}"))?;
        let family = self.records.family(spell);
        let ranks = self.index(at).ok().and_then(|i| self.abilities.get(i)).map_or(5, |a| a.ranks);
        let ctx = Context { records: self.records, family: &family, ranks };
        formula::shown(&ctx, name).map(|c| c.formula)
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
            Num::Said(n) => Ok(f64::from(n)),
            Num::Rest(at, name) => Ok(algebra::round(1.0 - plain(at, name)?)),
            Num::Inverse(at, name) => Ok(1.0 / plain(at, name)?.max(f64::EPSILON)),
            Num::Ratio(at, over, under) => Ok(algebra::round(plain(at, over)? / plain(at, under)?.max(f64::EPSILON))),
            Num::Charges(at) => {
                let found = self.abilities.get(self.index(at)?).and_then(|a| a.charges.as_ref());
                found.map(|c| f64::from(c.max)).ok_or_else(|| format!("{at} has no charges"))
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
        let found: Vec<Hit> =
            ability.into_iter().flat_map(|a| &a.hits).filter(|h| base(&h.source) == name).cloned().collect();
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
