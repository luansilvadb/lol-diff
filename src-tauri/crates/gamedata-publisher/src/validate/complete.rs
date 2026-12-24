//! Every record has what the app shows: abilities, names and texts in every language.

use gamedata::cdn::codes;
use gamedata::{DATA_LOCALES, SCHEMA};

use super::{Database, Reasons};
use crate::limits::SPELLS;

fn champions(db: &Database, reasons: &mut Reasons) {
    for champion in &db.champions {
        let id = &champion.id;
        let mut lacks = |what: String| reasons.add(codes::INCOMPLETE_CHAMPION, format!("{id}: {what}"));
        if champion.spells.len() != SPELLS {
            lacks(format!("{} abilities", champion.spells.len()));
        }
        for (lang, texts) in &db.texts {
            let Some(text) = texts.champions.get(id) else {
                lacks(format!("no {lang} texts"));
                continue;
            };
            let named = !text.name.is_empty() && !text.passive.name.is_empty();
            if !named || text.spells.len() != SPELLS || text.spells.iter().any(|spell| spell.name.is_empty()) {
                lacks(format!("a {lang} name or ability is missing"));
            }
        }
    }
}

fn items(db: &Database, reasons: &mut Reasons) {
    for item in &db.items {
        let mut lacks = |what: String| {
            reasons.add(codes::INCOMPLETE_ITEM, format!("{} ({}): {what}", item.name_en, item.id));
        };
        if item.name_en.is_empty() {
            lacks("no name".into());
        }
        for (lang, texts) in &db.texts {
            // An empty description is Riot's own on some items; a missing name is not.
            if texts.items.get(&item.id).is_none_or(|text| text.name.is_empty()) {
                lacks(format!("no {lang} name or text"));
            }
        }
    }
}

// meta.json is how the app decides whether it can use the database at all.
fn whole(db: &Database, published: Option<&Database>, reasons: &mut Reasons) {
    let languages: Vec<String> = DATA_LOCALES.iter().map(|(lang, _)| lang.to_string()).collect();
    let meta = &db.meta;
    let counted = meta.champions == db.champions.len() && meta.items == db.items.len();
    if meta.schema != Some(SCHEMA) || meta.languages.as_ref() != Some(&languages) || !counted {
        reasons.add(codes::DATABASE_INCOMPLETE, "meta.json does not match the database");
    }
    let empty = [
        ("champions", db.champions.is_empty()),
        ("items", db.items.is_empty()),
        ("runes", db.runes.trees.is_empty()),
        ("summoner spells", db.summoners.is_empty()),
    ];
    for (what, _) in empty.iter().filter(|(_, is_empty)| *is_empty) {
        reasons.add(codes::DATABASE_INCOMPLETE, format!("no {what}"));
    }
    if let Some(before) = published.map(|db| db.champions.len()) {
        if db.champions.len() < before {
            reasons.add(codes::FEWER_CHAMPIONS, format!("{} champions, {before} published", db.champions.len()));
        }
    }
}

pub(super) fn check(db: &Database, published: Option<&Database>, reasons: &mut Reasons) {
    whole(db, published, reasons);
    champions(db, reasons);
    items(db, reasons);
}
