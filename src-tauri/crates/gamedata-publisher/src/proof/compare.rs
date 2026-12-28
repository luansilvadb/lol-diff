//! The new database against the published one: what stopped counting, what changed with no reason
//! and what a new or changed record lacks. A gap the published sheet already had is no news.
//! A failing sheet gives way to the published one only where our code did not move either: what we
//! changed on purpose has passed our tests, so it goes out, marked.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::Value;

use super::atoms::Atoms;
use super::champion::carried as of_key;
use super::gear::{carried as of_effects, named, said};
use super::{delivered, elsewhere, prove, wording, Base, Code, Finding, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// The published sheet stays: neither the record nor the code changed and the new sheet fails it.
    Keep,
    /// The new sheet goes out, marked as under study: there is no sheet to fall back on, or it is
    /// our code that changed it.
    Study,
}

#[derive(Clone, Debug)]
pub struct Decision {
    pub kind: Kind,
    pub id: String,
    pub name: String,
    pub fate: Fate,
    /// Only what is wrong with this database and was not with the published one.
    pub findings: Vec<Finding>,
}

/// What the published database is asked about one of its records.
pub struct Compared<'a> {
    pub candidate: &'a Base<'a>,
    pub published: &'a Base<'a>,
    /// Whether the record still does what it did: the same words and the same public numbers.
    pub same: &'a dyn Fn(Kind, &str) -> bool,
    /// Whether not a byte of what the sheet is read from moved since it was published.
    pub identical: &'a dyn Fn(Kind, &str) -> bool,
    /// The same code read both, so an identical record has to give an identical sheet.
    pub same_reading: bool,
}

/// A finding without its quotes, as the published sheets remember it.
pub(super) fn gap(finding: &Finding) -> String {
    let what = finding.what.split(" (\"").next().unwrap_or_default();
    let code = serde_json::to_value(finding.code).ok().and_then(|code| code.as_str().map(str::to_string));
    format!("{} {}: {what}", code.unwrap_or_default(), finding.at)
}

// A gap remembered from before forms were told apart speaks for every form of its key. The memory
// that tells them apart says so (`formed`).
fn formed(published: Option<&Value>) -> bool {
    published.is_some_and(|sheet| sheet["proof"]["formed"] == true)
}

fn unformed(gap: &str) -> &str {
    match gap.rsplit_once(" of the ") {
        Some((head, tail)) if tail.ends_with(" form") => head,
        _ => gap,
    }
}

fn sheet<'a>(base: &'a Base, kind: Kind, id: &str) -> Option<&'a Value> {
    match kind {
        Kind::Champion => base.kit(id),
        _ => base.sheet(kind, id.parse().ok()?),
    }
}

// What the proof itself writes in a sheet is not the sheet.
fn plain(sheet: &Value) -> Value {
    let mut sheet = sheet.clone();
    if let Some(map) = sheet.as_object_mut() {
        map.remove("proof");
    }
    sheet
}

fn remembered(published: Option<&Value>) -> Option<BTreeSet<String>> {
    let gaps = published?.get("proof")?.get("gaps")?.as_array()?;
    Some(gaps.iter().filter_map(|gap| gap.as_str().map(str::to_string)).collect())
}

// Raw atoms and the promises they keep: a mechanic read another way still keeps the same ones.
fn counted(atoms: &Atoms) -> BTreeSet<String> {
    let raw = atoms.iter().filter(|atom| atom.counted && !atom.what.starts_with("mechanic "));
    let mut all: BTreeSet<String> = raw.map(|atom| atom.what.clone()).collect();
    all.extend(delivered::kept(atoms).into_iter().map(str::to_string));
    all
}

fn parts(kind: Kind, sheet: &Value) -> BTreeMap<String, Atoms> {
    if kind != Kind::Champion {
        return of_effects(sheet);
    }
    ["P", "Q", "W", "E", "R"].into_iter().map(|key| (key.to_string(), of_key(sheet, key))).collect()
}

/// What a published sheet counted, part by part; one that went out unchecked still tells what the
/// sheet before it counted.
pub(super) fn holds(kind: Kind, sheet: &Value) -> BTreeMap<String, BTreeSet<String>> {
    let carried = sheet.get("proof").and_then(|proof| proof.get("held"));
    let carried = carried.and_then(|held| BTreeMap::deserialize(held).ok());
    carried.unwrap_or_else(|| parts(kind, sheet).into_iter().map(|(at, atoms)| (at, counted(&atoms))).collect())
}

// An effect the game's own words no longer name was taken out or renamed by the game: what the
// words say now is checked on its own.
fn retired(compared: &Compared, kind: Kind, id: &str, effect: &str) -> bool {
    let names = |base: &Base| named(base, kind, id, effect);
    kind != Kind::Champion && names(compared.published) && !names(compared.candidate)
}

// Effect by effect, or key by key.
fn lost(compared: &Compared, kind: Kind, id: &str, before: &Value) -> Vec<Finding> {
    let after = sheet(compared.candidate, kind, id).map(|after| parts(kind, after)).unwrap_or_default();
    let mut out = Vec::new();
    let held = holds(kind, before).into_iter().filter(|(at, _)| !retired(compared, kind, id, at));
    for (at, before) in held {
        let now = after.get(&at).map(counted).unwrap_or_default();
        let words = |base: &Base| said(base, kind, id, &at);
        let (old, new) = (words(compared.published), words(compared.candidate));
        let misread = |what: &str| elsewhere::never_an_area(compared.candidate, id, &at, what);
        let gone = before.difference(&now).filter(|what| !wording::taken_back(what, &old, &new) && !misread(what));
        let gone: Vec<String> = gone.cloned().collect();
        if !gone.is_empty() {
            let what = format!("no longer counts: {}", gone.join(", "));
            out.push(Finding::new(Code::Lost, at, what));
        }
    }
    out
}

/// Under study in the published database: those gaps are still to be told.
fn studied(base: &Base, kind: Kind, id: &str) -> BTreeSet<String> {
    let listed = sheet(base, kind, id).and_then(|sheet| sheet.get("proof")?.get("study")?.as_array());
    listed.into_iter().flatten().filter_map(|at| at.as_str().map(str::to_string)).collect()
}

// Under study, or gone out in a round without proof: nothing to fall back on.
fn proven(base: &Base, kind: Kind, id: &str) -> bool {
    let unchecked = sheet(base, kind, id).is_some_and(|sheet| sheet["proof"]["unchecked"] == true);
    studied(base, kind, id).is_empty() && !unchecked
}

fn failures(compared: &Compared, kind: Kind, id: &str, known: bool) -> Vec<Finding> {
    let mut found = prove(compared.candidate, kind, id);
    found.retain(|finding| finding.sure);
    if !known {
        return found;
    }
    let before = sheet(compared.published, kind, id);
    let after = sheet(compared.candidate, kind, id);
    let memory = remembered(before);
    let old = memory.is_some() && !formed(before);
    let mut baseline = memory.unwrap_or_else(|| prove(compared.published, kind, id).iter().map(gap).collect());
    let open = studied(compared.published, kind, id);
    baseline.retain(|gap| !open.iter().any(|at| gap.split(' ').nth(1) == Some(&format!("{at}:"))));
    let told = |gap: String| baseline.contains(&gap) || (old && baseline.contains(unformed(&gap)));
    let mut all: Vec<Finding> = found.into_iter().filter(|finding| !told(gap(finding))).collect();
    if let Some(before) = before {
        all.extend(lost(compared, kind, id, before));
        let unmoved = compared.same_reading && (compared.identical)(kind, id);
        if unmoved && after.map(plain) != Some(plain(before)) {
            all.push(Finding::new(Code::Changed, "all", "nothing it is read from moved and the sheet did"));
        }
    }
    all
}

fn decide(compared: &Compared, kind: Kind, id: &str, name: &str, known: bool) -> Option<Decision> {
    let findings = failures(compared, kind, id, known);
    if findings.is_empty() {
        return None;
    }
    let proven = proven(compared.published, kind, id);
    let back = sheet(compared.published, kind, id).is_some() && compared.same_reading && (compared.same)(kind, id);
    let fallback = known && proven && back;
    let fate = if fallback { Fate::Keep } else { Fate::Study };
    Some(Decision { kind, id: id.to_string(), name: name.to_string(), fate, findings })
}

/// Every record of the candidate that fails.
pub fn compare(compared: &Compared) -> Vec<Decision> {
    let mut all = Vec::new();
    for kind in Kind::ALL {
        let known: BTreeSet<String> = compared.published.ids(kind).into_iter().map(|(id, _)| id).collect();
        for (id, name) in compared.candidate.ids(kind) {
            all.extend(decide(compared, kind, &id, &name, known.contains(&id)));
        }
    }
    all
}
