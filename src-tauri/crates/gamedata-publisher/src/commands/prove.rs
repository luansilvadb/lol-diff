//! `prove`: the proof of one record, or of every one, over database folders on disk. For whoever
//! writes sheets: it says what is missing and where, and publishes nothing.

use std::path::{Path, PathBuf};

use gamedata::kit_key;
use gamedata_kits::{said, Strings};
use serde_json::{json, Value};

use crate::proof::{self, Base, Compared, Kind, Parts, Words};
use crate::validate::{self, Database, Reasons};
use crate::{files, Error, Result};

#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub database: PathBuf,
    /// Compared against, when given.
    pub published: Option<PathBuf>,
    /// The game's files (`lol.stringtable.json`, `characters/<alias>.bin.json`), for the full
    /// tooltips; without them the short texts of the database are read.
    pub game: Option<PathBuf>,
    pub kind: Option<Kind>,
    pub id: Option<String>,
}

fn database(folder: &Path) -> Result<Database> {
    let mut reasons = Reasons::default();
    validate::read(folder, &mut reasons).ok_or_else(|| {
        let why = reasons.finish().into_iter().map(|reason| reason.detail).collect::<Vec<_>>().join("; ");
        Error::Refused(format!("{} does not read: {why}", folder.display()))
    })
}

fn json_file(path: &Path) -> Result<Value> {
    files::read_json(path)?.ok_or_else(|| Error::Refused(format!("{} is not there", path.display())))
}

fn words(game: &Path, db: &Database) -> Result<Words> {
    let strings = Strings::from_table(&json_file(&game.join("lol.stringtable.json"))?);
    let mut all = Words::new();
    for champion in &db.champions {
        let key = kit_key(&champion.id);
        let file = json_file(&game.join("characters").join(format!("{key}.bin.json")))?;
        all.insert(key.clone(), said(&key, &file, &strings));
    }
    Ok(all)
}

fn parts<'a>(db: &'a Database, folder: &Path) -> Result<Parts<'a>> {
    Parts::of(db).ok_or_else(|| Error::Refused(format!("{} has no English texts", folder.display())))
}

// Without the game's records, the database's own numbers and texts stand for them.
fn compared(asked: &Asked, published: &Path, candidate: &Base, words: &Words) -> Result<Value> {
    let old = database(published)?;
    let base = Base::new(parts(&old, published)?, words);
    let same = |kind: Kind, id: &str| proof::unmoved(base.parts(), candidate.parts(), kind, id);
    // Who read the two is not known here: taken for another code, so no sheet moved by itself and
    // none comes back.
    let compared = Compared { candidate, published: &base, same: &same, identical: &same, same_reading: false };
    let decisions = proof::compare(&compared);
    let wanted = |kind: Kind, id: &str| {
        asked.kind.is_none_or(|k| k == kind) && asked.id.as_deref().is_none_or(|w| w.eq_ignore_ascii_case(id))
    };
    let failing = decisions.iter().filter(|d| wanted(d.kind, &d.id)).map(|d| {
        let fate = if d.fate == proof::Fate::Keep { "keep-previous" } else { "under-study" };
        json!({ "kind": d.kind, "id": d.id, "name": d.name, "fate": fate, "findings": d.findings })
    });
    let unread = proof::newly_unread(candidate, &base, &wanted);
    Ok(json!({ "failing": failing.collect::<Vec<_>>(), "unread": unread }))
}

pub fn prove(asked: &Asked) -> Result<Value> {
    let db = database(&asked.database)?;
    let words = match &asked.game {
        Some(game) => words(game, &db)?,
        None => Words::new(),
    };
    let base = Base::new(parts(&db, &asked.database)?, &words);
    if let Some(published) = &asked.published {
        return compared(asked, published, &base, &words);
    }
    let answers =
        match (asked.kind, &asked.id) {
            (Some(kind), Some(id)) => vec![proof::answer(&base, kind, id)
                .ok_or_else(|| Error::Refused(format!("the database has no {} {id}", kind.name())))?],
            (Some(kind), None) => proof::all(&base, kind),
            (None, _) => Kind::ALL.into_iter().flat_map(|kind| proof::all(&base, kind)).collect(),
        };
    Ok(json!({ "records": answers }))
}
