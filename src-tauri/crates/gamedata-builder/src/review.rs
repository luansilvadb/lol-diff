//! A last look at a database before it is written: whoever asks gets the files as they are about
//! to go, may amend them, and has the game's own record of every champion, item and rune. It
//! happens before the table of usual builds, which is worked out from what is left here.

use std::collections::BTreeMap;

use gamedata::{kit_key, Item, RuneData};
use gamedata_kits::{said, Said, Strings};
use serde_json::Value;

use crate::model::{self, Inputs, StringTable};

pub struct Draft<'a> {
    /// champions.json, items.json and runes.json.
    pub champions: &'a mut String,
    pub items: &'a mut String,
    pub runes: &'a mut String,
    /// kits.json and gear.json.
    pub kits: &'a mut Vec<u8>,
    pub gear: &'a mut Vec<u8>,
    /// texts/<lang>.json of every language.
    pub texts: &'a [(&'static str, String)],
    pub evidence: &'a Evidence<'a>,
}

/// What the game itself says of each record: it moves when, and only when, the game moved.
#[derive(Default)]
pub struct Evidence<'a> {
    /// The full tooltips of each champion, by `kit_key`.
    pub words: BTreeMap<String, Vec<Said>>,
    pub champions: BTreeMap<String, &'a [u8]>,
    pub items: BTreeMap<u32, String>,
    pub runes: BTreeMap<u32, String>,
    /// The records every item and rune may read numbers from.
    pub shared: &'a [u8],
}

fn words(inputs: &Inputs, english: &StringTable) -> BTreeMap<String, Vec<Said>> {
    let strings = Strings::new(english.entries().map(|(key, text)| (key.clone(), text.clone())));
    let of = |champion: &model::SourceChampion| {
        let file: Value = model::parse(&champion.bin).ok()?;
        let key = kit_key(&champion.id);
        Some((key.clone(), said(&key, &file, &strings)))
    };
    inputs.champions.all.iter().filter_map(of).collect()
}

// The entries of a file of records that speak of `id`, under its own name or in `field`.
fn entries(file: &Value, name: &str, field: &str, id: u32) -> String {
    let all = file.as_object().into_iter().flatten();
    let own =
        all.filter(|(key, entry)| *key == name || entry.get(field).and_then(Value::as_u64) == Some(u64::from(id)));
    own.map(|(_, entry)| entry.to_string()).collect()
}

/// Gathered only for who looks: the champions' files are parsed once more for their words.
pub(crate) fn evidence<'a>(
    inputs: &'a Inputs,
    english: &StringTable,
    items: &[Item],
    runes: &RuneData,
) -> Evidence<'a> {
    let records: Value = model::parse(&inputs.files.items).unwrap_or_default();
    let perks: Value = model::parse(&inputs.files.perks).unwrap_or_default();
    let item = |item: &Item| {
        let shown = inputs.english.items.get(&item.id).map(|shown| format!("{}{}", shown.description, shown.price));
        let record = entries(&records, &format!("Items/{}", item.id), "itemID", item.id);
        (item.id, record + &shown.unwrap_or_default())
    };
    let all_runes = runes.trees.iter().flat_map(|tree| tree.slots.iter().flatten());
    Evidence {
        words: words(inputs, english),
        champions: inputs.champions.all.iter().map(|c| (c.id.clone(), c.bin.as_slice())).collect(),
        items: items.iter().map(item).collect(),
        runes: all_runes.map(|rune| (rune.id, entries(&perks, "", "mPerkId", rune.id))).collect(),
        shared: &inputs.files.shared,
    }
}
