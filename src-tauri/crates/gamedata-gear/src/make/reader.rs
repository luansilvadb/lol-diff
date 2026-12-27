//! What a recipe reads: the record's numbers, by name, remembering which ones it asked for so
//! `run` can find out which of them reached the sheet.

use std::cell::RefCell;
use std::collections::BTreeSet;

use gamedata::kit::{Formula, Hit, HitKind, Scope, Stat, Timing, When};

use crate::calc::{self, Calc};
use crate::record::Record;

pub type Read<T> = Result<T, String>;

/// How a recipe fails over a number the record lacks, before the number's name.
pub const NO_VALUE: &str = "no data value ";

pub struct Reader<'a> {
    pub record: &'a Record,
    pub ranged: bool,
    /// The item's, rune's or spell's own name, for pieces the text does not name.
    pub name: &'a str,
    /// The effect's own tooltip, where the few numbers that only exist as text are read.
    pub text: &'a str,
    /// Lower-case names of the values and calculations asked for.
    pub asked: &'a RefCell<BTreeSet<String>>,
}

impl Reader<'_> {
    fn note(&self, name: &str) {
        self.asked.borrow_mut().insert(name.to_lowercase());
    }

    /// A data value. One the record lacks is an error, never a zero.
    pub fn v(&self, name: &str) -> Read<f64> {
        self.note(name);
        self.record.value(name).ok_or_else(|| format!("{NO_VALUE}{name}"))
    }

    /// A data value that may be absent, as the files leave out zeros and whole effects alike.
    pub fn opt(&self, name: &str) -> Option<f64> {
        self.v(name).ok().filter(|v| *v != 0.0)
    }

    pub fn has(&self, name: &str) -> bool {
        self.record.value(name).is_some() || self.record.calc(name).is_some()
    }

    pub fn num(&self, name: &str) -> Read<Formula> {
        self.v(name).map(calc::constant)
    }

    /// The value for the owner's range: `melee` or `ranged`.
    pub fn split(&self, melee: &str, ranged: &str) -> Read<f64> {
        self.note(melee);
        self.note(ranged);
        self.v(if self.ranged { ranged } else { melee })
    }

    pub fn split_num(&self, melee: &str, ranged: &str) -> Read<Formula> {
        self.split(melee, ranged).map(calc::constant)
    }

    /// The record's "Cooldown", which most timed effects use.
    pub fn cooldown(&self) -> Read<Formula> {
        self.num("Cooldown")
    }

    pub fn calc(&self, name: &str) -> Read<Formula> {
        self.note(name);
        let read = |data: &str| self.note(data);
        Calc { record: self.record, ranged: self.ranged, read: &read }.named(name, 0)
    }

    pub fn split_calc(&self, melee: &str, ranged: &str) -> Read<Formula> {
        self.note(melee);
        self.note(ranged);
        self.calc(if self.ranged { ranged } else { melee })
    }

    /// The first of the calculations the record has: items name the same effect differently.
    pub fn first_calc(&self, names: &[&str]) -> Read<(Formula, String)> {
        let found = names.iter().find(|name| self.record.calc(name).is_some());
        let name = found.ok_or_else(|| format!("none of the calculations {names:?}"))?;
        Ok((self.calc(name)?, (*name).to_string()))
    }

    pub fn effect(&self, index: usize) -> Read<f64> {
        self.note(&format!("effect{index}amount"));
        self.record.effect(index).ok_or_else(|| format!("no effect amount {index}"))
    }

    /// `share` of one of the owner's stats.
    pub fn of(&self, stat: Stat, scope: Scope, share: f64) -> Formula {
        calc::scale(calc::stat_formula(stat, scope, false), share)
    }

    /// `share` of one of the target's stats.
    pub fn of_target(&self, stat: Stat, share: f64) -> Formula {
        calc::scale(calc::stat_formula(stat, Scope::Total, true), share)
    }

    /// Damage, healing or a shield from a calculation.
    pub fn hit(&self, kind: HitKind, name: &str) -> Read<Hit> {
        Ok(hit(kind, self.calc(name)?, name))
    }
}

/// An instant hit that always counts, once.
pub fn hit(kind: HitKind, formula: Formula, source: &str) -> Hit {
    Hit {
        kind,
        formula,
        timing: Timing::Instant,
        when: When::Always,
        count: 1.0,
        on_hit: false,
        crit: false,
        magic_only: false,
        below: None,
        seconds: None,
        replaces_attack: false,
        on_attack: false,
        source: source.to_string(),
        ranks_of: None,
    }
}
