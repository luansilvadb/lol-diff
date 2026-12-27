//! What a recommendation is worked out from: the sheets of champions, items and runes, and what
//! each champion usually brings and buys.

use std::collections::HashMap;

use coach::tested::keystone;
use coach::{appraise_match, main_lane, Build, Effort, Lane, Typical};
use fighters::Sheets;
use gamedata::gear::Gear;
use gamedata::{Champion, Kits};
use serde::de::DeserializeOwned;
use serde::Deserialize;

use super::question::{ItemQuestion, ItemSeat};

/// The texts of kits.json, gear.json and typical.json, and those of the items in English.
#[derive(Default)]
pub(crate) struct BookFiles {
    pub kits: Option<String>,
    pub gear: Option<String>,
    pub typical: Option<String>,
    pub names: Option<String>,
}

// What is read of a file of texts.
#[derive(Default, Deserialize)]
struct Texts {
    items: HashMap<u32, ItemText>,
}

#[derive(Deserialize)]
struct ItemText {
    #[serde(default)]
    effects: Vec<EffectText>,
}

#[derive(Deserialize)]
struct EffectText {
    name: String,
}

pub struct Book {
    pub sheets: Sheets,
    pub typical: Typical,
    // By item, the names its effects have in English, in the order every language tells them.
    effects: HashMap<u32, Vec<String>>,
}

fn parse<T: DeserializeOwned>(text: &Option<String>) -> Option<T> {
    serde_json::from_str(text.as_deref()?).ok()
}

impl Book {
    /// None when any of the files is missing or broken: there is nothing to go by then.
    pub(crate) fn read(files: BookFiles, champions: &[Champion]) -> Option<Book> {
        let kits: Kits = parse(&files.kits)?;
        let gear: Gear = parse(&files.gear)?;
        let typical = parse(&files.typical)?;
        // Without them effects are told by nothing but what they do.
        let names = parse::<Texts>(&files.names).unwrap_or_default().items.into_iter();
        let effects = names.map(|(id, item)| (id, item.effects.into_iter().map(|effect| effect.name).collect()));
        Some(Book { typical, sheets: Sheets::new(champions, kits, gear), effects: effects.collect() })
    }

    /// The place of an effect among those the texts tell of the item: the sheets only have its name
    /// in English.
    pub(super) fn place_of(&self, item: u32, effect: &str) -> Option<usize> {
        self.effects.get(&item)?.iter().position(|name| name.eq_ignore_ascii_case(effect))
    }

    /// Also what the shop does not sell, such as what an item turns into.
    pub(super) fn describes(&self, id: u32) -> bool {
        self.sheets.items().any(|item| item.id == id)
    }

    // Without one, where the champion is played most.
    fn lane(&self, champion: &str, lane: Option<&str>) -> Lane {
        lane.and_then(Lane::from_role).or_else(|| main_lane(&self.sheets, champion)).unwrap_or_default()
    }

    /// What the champion usually buys in the lane; without one, where it is played most.
    pub fn usual(&self, champion: &str, lane: Option<&str>) -> Option<&Build> {
        self.typical.build(champion, self.lane(champion, lane))
    }

    /// Whether people who bring what `me` did build each of `items`. Where nobody counted, anybody may.
    pub(super) fn suits(&self, me: &ItemSeat, items: &[u32]) -> bool {
        let rune = me.keystone.or_else(|| me.runes.as_ref()?.first().copied());
        let choices = |champion: &str| self.typical.tested.as_ref()?.choices(champion, self.lane(champion, me.role.as_deref()));
        let choices = me.champion.as_deref().and_then(choices);
        rune.zip(choices).is_none_or(|(rune, choices)| choices.apart.goes(keystone(rune), items))
    }

    /// Seconds of fighting each of these orders is worth in the match, over buying nothing. For
    /// development: the screens tell no numbers.
    pub fn weigh(&self, question: &ItemQuestion, effort: &Effort, orders: &[Vec<u32>]) -> Option<Vec<f64>> {
        appraise_match(&self.sheets, &self.typical, &question.known(self), effort, orders)
    }
}
