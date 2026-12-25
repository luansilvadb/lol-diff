//! What a recommendation is worked out from: the sheets of champions, items and runes, and what
//! each champion usually buys.

use std::sync::OnceLock;

use coach::{appraise_match, main_lane, Build, Effort, Lane, Typical};
use fighters::Sheets;
use gamedata::gear::Gear;
use gamedata::{Champion, Kits};
use serde::de::DeserializeOwned;

use super::question::ItemQuestion;
use super::trial::with_copies;

/// The texts of kits.json, gear.json and typical.json.
#[derive(Default)]
pub(crate) struct BookFiles {
    pub kits: Option<String>,
    pub gear: Option<String>,
    pub typical: Option<String>,
}

pub struct Book {
    pub sheets: Sheets,
    pub typical: Typical,
    // Sheets with more items, only for telling what each one is there for: made when first asked,
    // from the files, because nothing else needs them twice.
    trial: OnceLock<Option<Sheets>>,
    files: BookFiles,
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
        Some(Book { typical, sheets: Sheets::new(champions, kits, gear), trial: OnceLock::new(), files })
    }

    pub(super) fn trial(&self) -> Option<&Sheets> {
        let make = || {
            let champions: Vec<Champion> = self.sheets.champions().cloned().collect();
            Some(Sheets::new(&champions, parse(&self.files.kits)?, with_copies(parse(&self.files.gear)?)))
        };
        self.trial.get_or_init(make).as_ref()
    }

    /// Also what the shop does not sell, such as what an item turns into.
    pub(super) fn describes(&self, id: u32) -> bool {
        self.sheets.items().any(|item| item.id == id)
    }

    /// What the champion usually buys in the lane; without one, where it is played most.
    pub fn usual(&self, champion: &str, lane: Option<&str>) -> Option<&Build> {
        let lane = lane.and_then(Lane::from_role).or_else(|| main_lane(&self.sheets, champion));
        self.typical.build(champion, lane.unwrap_or_default())
    }

    /// Seconds of fighting each of these orders is worth in the match, over buying nothing. For
    /// development: the screens tell no numbers.
    pub fn weigh(&self, question: &ItemQuestion, effort: &Effort, orders: &[Vec<u32>]) -> Option<Vec<f64>> {
        appraise_match(&self.sheets, &self.typical, &question.known(self), effort, orders)
    }
}
