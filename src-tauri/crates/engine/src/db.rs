//! The loaded database with lookup tables, as src/core/data/store.ts builds it.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use coach::draft::DraftTable;
use gamedata::{
    Champion, DbMeta, Item, RawDatabase, RuneData, SummonerSpell, DRAFT_FILE, GEAR_FILE, KITS_FILE, TYPICAL_FILE,
};
use serde::de::DeserializeOwned;

use crate::plan::{Book, BookFiles};

const ENGLISH: &str = "texts/en.json";

fn parse<T: DeserializeOwned>(text: Option<String>) -> Option<T> {
    serde_json::from_str(&text?).ok()
}

pub struct Db {
    raw: RawDatabase,
    by_id: HashMap<String, usize>,
    by_key: HashMap<u32, usize>,
    item_by_id: HashMap<u32, usize>,
    // Large, and only what to buy needs it: read at the first question about that.
    book: OnceLock<Option<Book>>,
    book_files: Mutex<BookFiles>,
    // Read at the first draft.
    draft: OnceLock<Option<DraftTable>>,
    draft_file: Mutex<Option<String>>,
}

// The position of each record under its key; a repeated key means the last record.
fn index<'a, T: 'a, K: std::hash::Hash + Eq>(records: &'a [T], key: impl Fn(&'a T) -> K) -> HashMap<K, usize> {
    records.iter().enumerate().map(|(at, record)| (key(record), at)).collect()
}

impl Db {
    pub fn new(raw: RawDatabase) -> Self {
        let by_id = index(&raw.champions, |c| c.id.clone());
        let by_key = index(&raw.champions, |c| c.key);
        let item_by_id = index(&raw.items, |i| i.id);
        Db {
            raw,
            by_id,
            by_key,
            item_by_id,
            book: OnceLock::new(),
            book_files: Mutex::default(),
            draft: OnceLock::new(),
            draft_file: Mutex::default(),
        }
    }

    /// Reads a database folder: `file` gives the text of one of its files. A file missing or
    /// broken counts as empty.
    pub fn read(mut file: impl FnMut(&str) -> Option<String>) -> Self {
        let db = Db::new(RawDatabase {
            meta: parse(file("meta.json")),
            champions: parse(file("champions.json")).unwrap_or_default(),
            items: parse(file("items.json")).unwrap_or_default(),
            runes: parse(file("runes.json")).unwrap_or_default(),
            summoners: parse(file("summoners.json")).unwrap_or_default(),
        });
        let files = BookFiles { kits: file(KITS_FILE), gear: file(GEAR_FILE), typical: file(TYPICAL_FILE), names: file(ENGLISH) };
        Db { book_files: Mutex::new(files), draft_file: Mutex::new(file(DRAFT_FILE)), ..db }
    }

    /// What recommendations of items are worked out from; None for a database without it.
    pub fn book(&self) -> Option<&Book> {
        let read = || {
            let files = std::mem::take(&mut *self.book_files.lock().unwrap_or_else(PoisonError::into_inner));
            Book::read(files, self.champions())
        };
        self.book.get_or_init(read).as_ref()
    }

    /// What every pair of champions comes to; None for a database without it.
    pub fn draft(&self) -> Option<&DraftTable> {
        let read = || {
            let file = std::mem::take(&mut *self.draft_file.lock().unwrap_or_else(PoisonError::into_inner));
            parse::<DraftTable>(file).filter(DraftTable::is_whole)
        };
        self.draft.get_or_init(read).as_ref()
    }

    pub fn meta(&self) -> Option<&DbMeta> {
        self.raw.meta.as_ref()
    }

    pub fn champions(&self) -> &[Champion] {
        &self.raw.champions
    }

    pub fn items(&self) -> &[Item] {
        &self.raw.items
    }

    pub fn runes(&self) -> &RuneData {
        &self.raw.runes
    }

    pub fn summoners(&self) -> &[SummonerSpell] {
        &self.raw.summoners
    }

    pub fn champion(&self, id: &str) -> Option<&Champion> {
        self.by_id.get(id).and_then(|&at| self.raw.champions.get(at))
    }

    pub fn champion_by_key(&self, key: u32) -> Option<&Champion> {
        self.by_key.get(&key).and_then(|&at| self.raw.champions.get(at))
    }

    pub fn item(&self, id: u32) -> Option<&Item> {
        self.item_by_id.get(&id).and_then(|&at| self.raw.items.get(at))
    }

    /// The item a request names, if any: the number may be null, negative or not whole.
    pub fn item_of(&self, id: Option<f64>) -> Option<&Item> {
        let id = id?;
        (id.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&id)).then(|| self.item(id as u32)).flatten()
    }
}
