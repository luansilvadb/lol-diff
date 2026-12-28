//! The pages of every champion, looked for once and kept: it takes a thread seconds for each.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use coach::follow::{champions, decisions, name, page_id, pages_of, Decision, Pages, Place};
use coach::{Lane, Typical};

use super::asked::Asked;
use super::kept::folder;
use crate::cli::load::{read, write, Data};

/// A lane with a smaller part of a champion's matches than this is left out.
const OWN_LANE: f64 = 0.1;

/// The pages in each lane of every champion.
pub type All = BTreeMap<String, Vec<(Lane, Pages)>>;

/// The lanes of a champion, each with the keystones and second trees taken there.
fn places(data: &Data, champion: &str, all: &[Decision]) -> Vec<Place> {
    let lanes = [
        Lane::Top,
        Lane::Jungle,
        Lane::Middle,
        Lane::Bottom,
        Lane::Support,
    ];
    let place = |lane: Lane| {
        let there: Vec<&Decision> = all.iter().filter(|one| one.lane() == lane).collect();
        if (there.len() as f64) < OWN_LANE * all.len() as f64 {
            return None;
        }
        let taken = there.iter().map(|one| page_id(&data.sheets, &one.runes));
        let taken: BTreeSet<u32> = taken.collect();
        Some((champion.to_string(), lane, taken.into_iter().collect()))
    };
    lanes.into_iter().filter_map(place).collect()
}

pub fn looked(
    from: &Path,
    asked: &Asked,
    (data, typical): (&Data, &Typical),
) -> Result<All, String> {
    // Not the name of before: what was kept under it lacks the pages that are only valued.
    let path = folder().join("paginas-valor.json");
    let mut out: All = if asked.kept && path.exists() {
        read(&path)?
    } else {
        All::new()
    };
    let mut wanted = Vec::new();
    for file in champions(from, asked.champion.as_deref())? {
        if !out.contains_key(name(&file)) {
            wanted.extend(places(data, name(&file), &decisions(&file)?));
        }
    }
    let found = pages_of((&data.sheets, typical), &wanted, asked.threads);
    for ((champion, lane, _), pages) in wanted.into_iter().zip(found) {
        out.entry(champion).or_default().push((lane, pages));
    }
    write(&path, &out)?;
    Ok(out)
}
