//! The robot's step, before a database is written: each new sheet is held against the published
//! one; one that fails where neither the game nor our code moved gives way to the published one,
//! and the rest of what fails goes out marked as under study. Nothing here ever holds the database.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gamedata::gear::{ItemSheet, RuneSheet};
use gamedata::kit::Kit;
use gamedata::{kit_key, Champion, DbTexts, Item, RuneData, GEAR_FILE, KITS_FILE};
use gamedata_builder::review::Draft;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use serde_json::Value;

use super::compare::gap;
use super::memory::{record, remember, remembered, tooltips};
use super::write::{self, GearFile};
use super::{compare, newly_unread, unmoved, Base, Compared, Decision, Fate, Kind, Parts};
use crate::files;
use crate::validate::{sheets_would_hold, Database};

/// The published database: read, and where its files are.
pub struct Previous<'a> {
    pub db: &'a Database,
    pub folder: &'a Path,
}

#[derive(Debug, Default)]
pub struct Reviewed {
    /// A line for each record whose published sheet stays.
    pub kept: Vec<String>,
    /// A line for each record that goes out as under study.
    pub studied: Vec<String>,
    /// What the reading newly gives up on or reads by approximation.
    pub unread: Vec<String>,
    /// One for each thing wrong, to tell the owner of it once.
    pub problems: BTreeSet<String>,
}

pub(super) type Kits = BTreeMap<String, Box<RawValue>>;

struct Candidate {
    champions: Vec<Champion>,
    items: Vec<Item>,
    runes: RuneData,
    english: DbTexts,
    kits: Value,
    gear: Value,
}

impl Candidate {
    fn of(draft: &Draft) -> Result<Self, String> {
        fn read<T: DeserializeOwned>(name: &str, bytes: &[u8]) -> Result<T, String> {
            serde_json::from_slice(bytes).map_err(|e| format!("{name}: {e}"))
        }
        let english = draft.texts.iter().find(|(lang, _)| *lang == "en").ok_or("no English texts")?;
        Ok(Self {
            champions: read("champions.json", draft.champions.as_bytes())?,
            items: read("items.json", draft.items.as_bytes())?,
            runes: read("runes.json", draft.runes.as_bytes())?,
            english: read("texts/en.json", english.1.as_bytes())?,
            kits: read(KITS_FILE, draft.kits)?,
            gear: read(GEAR_FILE, draft.gear)?,
        })
    }

    fn parts(&self) -> Parts<'_> {
        let (champions, items, runes) = (&self.champions, &self.items, &self.runes);
        Parts { champions, items, runes, english: &self.english, kits: &self.kits, gear: &self.gear }
    }
}

fn raw<T: DeserializeOwned>(folder: &Path, name: &str) -> Result<T, String> {
    let bytes = files::read(&folder.join(name)).map_err(|e| e.to_string())?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))
}

// A sheet of an older reading that this code cannot read may not come back.
fn reads<T: DeserializeOwned>(sheet: &RawValue) -> bool {
    serde_json::from_str::<T>(sheet.get()).is_ok()
}

struct Files {
    kits: Kits,
    gear: GearFile,
}

fn put_back(files: &mut Files, old: &Files, decision: &Decision) -> bool {
    if decision.kind == Kind::Champion {
        let key = kit_key(&decision.id);
        let Some(sheet) = old.kits.get(&key).filter(|sheet| reads::<Kit>(sheet)) else { return false };
        files.kits.insert(key, sheet.clone());
        return true;
    }
    let id = decision.id.parse().ok();
    let readable: fn(&RawValue) -> bool;
    let (from, to) = if decision.kind == Kind::Rune {
        readable = reads::<RuneSheet>;
        (&old.gear.runes, &mut files.gear.runes)
    } else {
        readable = reads::<ItemSheet>;
        (&old.gear.items, &mut files.gear.items)
    };
    let Some(sheet) = from.iter().find(|sheet| write::id(sheet) == id && readable(sheet)) else { return false };
    match to.iter_mut().find(|now| write::id(now) == id) {
        Some(now) => *now = sheet.clone(),
        None => to.push(sheet.clone()),
    }
    true
}

/// The records to mark, by id, each with where it lacks something.
pub(super) type Studied = BTreeMap<Kind, BTreeMap<String, Vec<String>>>;

fn places(decision: &Decision) -> Vec<String> {
    let places: BTreeSet<&str> = decision.findings.iter().map(|finding| finding.at.as_str()).collect();
    places.into_iter().map(str::to_string).collect()
}

fn line(decision: &Decision) -> String {
    let what: Vec<String> = decision.findings.iter().map(|f| format!("{}: {}", f.at, gap_text(f))).collect();
    format!("{} {}: {}", decision.kind.name(), decision.name, what.join("; "))
}

fn gap_text(finding: &super::Finding) -> &str {
    finding.what.split(" (\"").next().unwrap_or_default()
}

fn settle(files: &mut Files, old: Option<&Files>, decisions: Vec<Decision>) -> (Reviewed, Studied) {
    let mut reviewed = Reviewed::default();
    let mut studied = Studied::new();
    for decision in decisions {
        let problem = |f: &super::Finding| format!("{} {}: {}", decision.kind.name(), decision.id, gap(f));
        reviewed.problems.extend(decision.findings.iter().map(problem));
        let kept = decision.fate == Fate::Keep && old.is_some_and(|old| put_back(files, old, &decision));
        if kept {
            reviewed.kept.push(line(&decision));
        } else {
            reviewed.studied.push(line(&decision));
            studied.entry(decision.kind).or_default().insert(decision.id.clone(), places(&decision));
        }
    }
    (reviewed, studied)
}

type Judged = (Vec<Decision>, Vec<String>);

fn judged(candidate: &Base, previous: &Previous, draft: &Draft, same_reading: bool) -> Result<Judged, String> {
    let old = Parts::of(previous.db).ok_or("the published database has no English texts")?;
    let published = Base::new(old, candidate.words);
    // What it does is what the player reads and the public numbers: a game file that only renamed a
    // field changes neither.
    let same = |kind: Kind, id: &str| {
        let worded = remembered(&published, kind, id, "said").is_none_or(|said| said == tooltips(draft.evidence, id));
        worded && unmoved(published.parts(), candidate.parts(), kind, id)
    };
    let identical = |kind: Kind, id: &str| {
        let now = || record(draft.evidence, candidate.parts().english, kind, id);
        remembered(&published, kind, id, "record").is_some_and(|known| known == now())
    };
    let compared = Compared { candidate, published: &published, same: &same, identical: &identical, same_reading };
    let mut decisions = compare(&compared);
    let new = candidate.parts();
    // Sheets that hold the data by themselves are judged by whoever approves it, as they are.
    if sheets_would_hold(previous.db, new.champions, new.items, new.kits, new.gear) {
        decisions.iter_mut().for_each(|decision| decision.fate = Fate::Study);
    }
    Ok((decisions, newly_unread(candidate, &published, &|_, _| true)))
}

/// Amends `draft` against `previous`, if there is one. On an error the draft is left as it was.
pub fn review(previous: Option<&Previous>, draft: &mut Draft, same_reading: bool) -> Result<Reviewed, String> {
    let read = Candidate::of(draft)?;
    let candidate = Base::new(read.parts(), &draft.evidence.words);
    let mut new = Files {
        kits: serde_json::from_slice(draft.kits).map_err(|e| e.to_string())?,
        gear: serde_json::from_slice(draft.gear).map_err(|e| e.to_string())?,
    };
    let ((found, unread), old) = match previous {
        Some(previous) => {
            let old = Files { kits: raw(previous.folder, KITS_FILE)?, gear: raw(previous.folder, GEAR_FILE)? };
            (judged(&candidate, previous, draft, same_reading)?, Some(old))
        }
        None => (Judged::default(), None),
    };
    let (mut reviewed, studied) = settle(&mut new, old.as_ref(), found);
    reviewed.unread = unread;
    remember((&mut new.kits, &mut new.gear), &candidate, draft.evidence, &studied);
    let kits = serde_json::to_vec(&new.kits).map_err(|e| e.to_string())?;
    let gear = serde_json::to_vec(&new.gear).map_err(|e| e.to_string())?;
    let files = [(Kind::Champion, &mut *draft.champions), (Kind::Item, &mut *draft.items), (Kind::Rune, &mut *draft.runes)];
    for (kind, file) in files {
        if let Some(targets) = studied.get(&kind) {
            write::mark(file, targets).map_err(|e| e.to_string())?;
        }
    }
    (*draft.kits, *draft.gear) = (kits, gear);
    Ok(reviewed)
}
