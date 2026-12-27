//! Everything that does not change from one question to the next: sheets, items and usual builds.

use advisor::{Catalog, Held, Situation};
use combat::{Fighter, Stats};
use fighters::{prepare, Origins, Person, Prepared, Sheets};
use gamedata::gear::ItemSheet;
use gamedata::Champion;

use crate::future::{Actor, Skills};
use crate::judge::credited;
use crate::skills::{Ranks, Rules};
use crate::typical::Typical;

pub(crate) struct Book<'a> {
    pub sheets: &'a Sheets,
    /// Every item's sheet, by id.
    pub items: Vec<ItemSheet>,
    pub catalog: Catalog,
    pub typical: &'a Typical,
}

/// The items in one order, whatever order the sheets keep them in.
fn items(sheets: &Sheets) -> Vec<ItemSheet> {
    let mut items: Vec<ItemSheet> = sheets.items().cloned().collect();
    items.sort_by_key(|item| item.id);
    items
}

/// The champions in the order of their ids.
pub(crate) fn champions(sheets: &Sheets) -> Vec<&Champion> {
    let mut all: Vec<&Champion> = sheets.champions().collect();
    all.sort_by(|a, b| a.id.cmp(&b.id));
    all
}

impl<'a> Book<'a> {
    pub fn new(sheets: &'a Sheets, typical: &'a Typical) -> Book<'a> {
        let items = items(sheets);
        Book {
            sheets,
            catalog: Catalog::new(&items),
            items,
            typical,
        }
    }

    /// A match nobody knows anything of yet.
    pub fn usual(&self) -> Situation {
        let usual = Situation::default();
        Situation {
            deadly: self.typical.deadly.unwrap_or(usual.deadly),
            ..usual
        }
    }

    pub fn champion(&self, id: &str) -> Option<&Champion> {
        self.sheets
            .champions()
            .find(|c| c.id.eq_ignore_ascii_case(id))
    }

    /// Whether there is a sheet to fight with.
    pub fn knows(&self, id: &str) -> bool {
        let person = Person {
            champion: id.to_string(),
            level: 1,
            ranks: Some([1, 0, 0, 0]),
            ..Person::default()
        };
        prepare(self.sheets, &person).is_some()
    }

    pub fn ranged(&self, id: &str) -> bool {
        self.champion(id).is_some_and(|c| c.attack_type == "RANGED")
    }

    /// The ranks of `actor` at `minute`, when it is of this level.
    pub fn ranks(&self, actor: &Actor, minute: f64, level: u8) -> Option<Ranks> {
        let (seen, order) = match &actor.perks.skills {
            Skills::Fixed(ranks) => return Some(*ranks),
            Skills::Going { seen, order, .. } => (*seen, order),
        };
        if order.is_empty() {
            // A table from before orders were kept: what is seen now says nothing of later levels.
            let now = seen.filter(|_| minute - actor.player.minute < 1.0);
            return now.or_else(|| self.typical.ranks(&actor.champion, level));
        }
        let rules = Rules::of(self.champion(&actor.champion)?);
        Some(rules.follow(seen.unwrap_or_default(), order, level))
    }

    /// `actor` at `minute`, ready to be given items. `alone` is without a team around.
    pub fn body(&self, actor: &Actor, minute: f64, alone: bool) -> Option<Body<'a>> {
        let (perks, level) = (&actor.perks, actor.level_at(minute));
        let person = Person {
            champion: actor.champion.clone(),
            level,
            minute,
            runes: perks.runes.clone(),
            shards: perks.shards.clone(),
            spells: perks.spells.clone(),
            ranks: self.ranks(actor, minute, level),
            counters: actor.counters_at(minute),
            alone,
        };
        prepare(self.sheets, &person).map(Body::new)
    }
}

/// A champion waiting for its items.
pub(crate) struct Body<'a> {
    ready: Prepared<'a>,
    /// Its numbers with no item at all.
    bare: Stats,
}

fn listed(held: &Held) -> Vec<(u32, f64)> {
    held.items().iter().map(|i| (i.id, i.units)).collect()
}

impl<'a> Body<'a> {
    fn new(ready: Prepared<'a>) -> Body<'a> {
        let bare = ready.with(&[]).stats;
        Body { ready, bare }
    }

    /// Those of `Book::ranks`, or what the sheet itself makes of the level where nobody knows.
    pub fn ranks(&self) -> Ranks {
        self.ready.ranks()
    }

    /// The fighter as it is.
    pub fn with(&self, held: &Held) -> Fighter {
        self.ready.with(&listed(held))
    }

    /// The fighter as its items are judged: `judge::credited`.
    pub fn judged(&self, held: &Held) -> Fighter {
        credited(self.with(held), &self.bare)
    }

    /// `judged`, and where each ability and effect of the fighter comes from.
    pub fn explained(&self, held: &Held) -> (Fighter, Origins) {
        let (full, origins) = self.ready.explained(&listed(held));
        (credited(full, &self.bare), origins)
    }
}
