use std::sync::OnceLock;

use combat::{Ability, Fighter};
use gamedata::kit::Kit;
use gamedata::Champion as Sheet;

use crate::assemble::Origins;
use crate::context::{Ctx, Final, Who};
use crate::gear::{self, Plan};
use crate::kit::{self, Champion};
use crate::late::Late;
use crate::left_out::LeftOut;
use crate::stats::{finish, Bag, Body, Rule, Sources};
use crate::{profile, Person, Sheets};

/// Everything that does not depend on the items, worked out once.
pub struct Prepared<'a> {
    sheets: &'a Sheets,
    pub(crate) who: Who,
    pub(crate) body: Body,
    /// The body one level up, for an item that gives the level.
    pub(crate) next: Body,
    pub(crate) champion: Champion<'a>,
    pub(crate) spells: Vec<Late<'a, Ability>>,
    /// Runes and shards.
    pub(crate) runes: Vec<Plan<'a>>,
    pub(crate) bag: Bag,
    pub(crate) rules: Vec<Rule<'a>>,
    /// Each item is translated the first time it is asked for.
    items: Vec<OnceLock<Plan<'a>>>,
    left_out: Vec<LeftOut>,
}

/// `None` for a champion no sheet knows.
pub fn prepare<'a>(sheets: &'a Sheets, person: &Person) -> Option<Prepared<'a>> {
    let (champion, kit) = sheets.champion(&person.champion)?;
    let who = profile::who(sheets, person, champion, kit);
    let mut prepared = Prepared::bare(sheets, champion, kit, who);
    prepared.add_runes(person);
    let ctx = Ctx::early(&prepared.who);
    let spells = person.spells.iter().filter_map(|id| gear::spell(&ctx, sheets.spell(*id)?)).collect();
    let left_out = ctx.take_notes();
    prepared.spells = spells;
    prepared.left_out.extend(left_out);
    prepared.items = sheets.items().map(|_| OnceLock::new()).collect();
    Some(prepared)
}

impl<'a> Prepared<'a> {
    /// The champion alone, with nothing of its own choosing.
    pub(crate) fn bare(sheets: &'a Sheets, champion: &Sheet, kit: &'a Kit, who: Who) -> Self {
        let ctx = Ctx::early(&who);
        let translated = kit::champion(&ctx, kit);
        let left_out = ctx.take_notes();
        Self {
            sheets,
            body: Body::at(champion, &kit.attack, who.level),
            next: Body::at(champion, &kit.attack, who.level.saturating_add(1)),
            bag: translated.bag,
            champion: translated,
            spells: Vec::new(),
            runes: Vec::new(),
            rules: Vec::new(),
            items: Vec::new(),
            left_out,
            who,
        }
    }

    fn add_runes(&mut self, person: &Person) {
        let (sheets, who) = (self.sheets, &self.who);
        let ctx = Ctx::early(who);
        let runes = person.runes.iter().filter_map(|id| sheets.rune(*id)).map(|sheet| gear::rune(&ctx, sheet));
        let shards = person.shards.iter().filter_map(|id| sheets.shard(*id)).map(|sheet| gear::shard(&ctx, sheet));
        self.runes = runes.chain(shards).collect();
        for plan in &self.runes {
            self.left_out.extend(plan.left_out.iter().cloned());
            for growth in &plan.growth {
                gear::grown(growth, who.stacks.still(&growth.name).unwrap_or(0.0), &mut self.rules);
            }
            let units = plan.growth.first().and_then(|growth| who.stacks.still(&growth.name)).unwrap_or(0.0);
            for group in &plan.groups {
                group.flat.iter().for_each(|(stat, amount)| self.bag.add(*stat, *amount));
                self.rules.extend(group.ready(units));
            }
        }
        // No item gives any, so what items wait for is known before them.
        self.who.item_haste = self.stats(&self.body, self.bag, &self.rules).item_haste;
    }

    /// The final stats of the champion with these sums and rules.
    pub(crate) fn stats(&self, body: &Body, bag: Bag, rules: &[Rule<'a>]) -> Final {
        let (who, crit, champion) = (&self.who, &self.champion.crit, self.champion.rules.as_slice());
        finish(&Sources { who, body, crit, pace: self.champion.pace, bag, rules, champion })
    }

    /// Ranks of Q, W, E and R, given or worked out.
    pub fn ranks(&self) -> [u8; 4] {
        let [_, q, w, e, r] = self.who.ranks;
        [q, w, e, r]
    }

    /// What the champion's, the runes' and the spells' sheets say that did not make it.
    pub fn left_out(&self) -> &[LeftOut] {
        &self.left_out
    }

    /// The same for one item in this owner's hands.
    pub fn item_left_out(&self, id: u32) -> Vec<LeftOut> {
        self.plan(id).map(|(plan, _)| plan.left_out.clone()).unwrap_or_default()
    }

    /// The translation of an item, and the item it has become if that is another.
    fn plan(&self, id: u32) -> Option<(&Plan<'a>, &'a gamedata::gear::ItemSheet)> {
        let (index, sheet) = self.sheets.item(id)?;
        let plan = self.items.get(index)?.get_or_init(|| gear::item(&Ctx::early(&self.who).of_an_item(), sheet));
        Some((plan, sheet))
    }

    /// The same item, or what it turns into with this many units.
    pub(crate) fn held(&self, id: u32, units: f64) -> Option<&Plan<'a>> {
        let (plan, _) = self.plan(id)?;
        let full = |growth: &&gamedata::gear::Growth| growth.max.is_some_and(|max| units >= max);
        let becomes = plan.growth.iter().copied().find(full).and_then(|growth| growth.becomes);
        becomes.and_then(|id| self.plan(id)).map_or(Some(plan), |(plan, _)| Some(plan))
    }

    /// The fighter holding `items`, each an id with the units its growth has piled up.
    pub fn with(&self, items: &[(u32, f64)]) -> Fighter {
        self.build(items, None)
    }

    /// The same, also telling where each part came from. For development.
    pub fn explained(&self, items: &[(u32, f64)]) -> (Fighter, Origins) {
        let mut origins = Origins::default();
        let fighter = self.build(items, Some(&mut origins));
        (fighter, origins)
    }
}
