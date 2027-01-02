//! What keeps a database from going out: it is not whole, somebody gets no build, or it has much less
//! than the published one. A patch may change any number, and a source that broke changes them all.

use std::collections::HashSet;
use std::path::Path;

use engine::screens::{champion_page, ChampionAnswer, ChampionRequest};
use engine::{Build, Db};
use gamedata::{Champion, DbTexts, Item, DATA_LOCALES};

/// Share of the published records that may be gone, or come without something they had.
const LOST: f64 = 0.05;
/// Share of the records that may have a number more than doubled or halved.
const JUMPED: f64 = 0.1;
/// Names told of one problem.
const TOLD: usize = 5;

#[derive(Default)]
struct Problems(Vec<String>);

impl Problems {
    /// One line for all of a kind, when more than `most` of them are there.
    fn add(&mut self, what: &str, who: Vec<String>, most: usize) {
        if who.len() > most {
            let some = who.iter().take(TOLD).cloned().collect::<Vec<_>>().join(", ");
            self.0.push(format!("{what}: {} ({some})", who.len()));
        }
    }
}

fn repeated<T: std::hash::Hash + Eq + ToString + Copy>(ids: impl Iterator<Item = T>) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.filter(|id| !seen.insert(*id)).map(|id| id.to_string()).collect()
}

fn is_number(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

fn whole(db: &Db, folder: &Path, problems: &mut Problems) {
    problems.add("champion listed twice", repeated(db.champions().iter().map(|one| one.id.as_str())), 0);
    problems.add("item listed twice", repeated(db.items().iter().map(|one| one.id)), 0);
    let champions = |is: fn(&&Champion) -> bool| db.champions().iter().filter(is).map(|one| one.id.clone()).collect();
    problems.add("champion without four abilities", champions(|one| one.spells.len() != 4), 0);
    problems.add("champion without health", champions(|one| one.stats.get("hp").is_none_or(|hp| *hp <= 0.0)), 0);
    let numbers = |one: &&Champion| !one.stats.values().chain(one.ratings.values()).all(|value| is_number(*value));
    problems.add("champion with a broken number", db.champions().iter().filter(numbers).map(|one| one.id.clone()).collect(), 0);
    let broken = |one: &&Item| !one.features.stats.values().all(|value| is_number(*value));
    problems.add("item with a broken number", db.items().iter().filter(broken).map(|one| one.name_en.clone()).collect(), 0);
    for (lang, _) in DATA_LOCALES {
        let text = std::fs::read_to_string(folder.join(format!("texts/{lang}.json"))).unwrap_or_default();
        let Ok(texts) = serde_json::from_str::<DbTexts>(&text) else {
            problems.0.push(format!("texts/{lang}.json does not read"));
            continue;
        };
        let named = |one: &&Champion| texts.champions.get(&one.id).is_none_or(|text| text.name.is_empty());
        let unnamed = db.champions().iter().filter(named).map(|one| one.id.clone()).collect();
        problems.add(&format!("champion without a name in {lang}"), unnamed, 0);
        let named = |one: &&Item| texts.items.get(&one.id).is_none_or(|text| text.name.is_empty());
        let unnamed = db.items().iter().filter(named).map(|one| one.name_en.clone()).collect();
        problems.add(&format!("item without a name in {lang}"), unnamed, 0);
    }
}

// What is missing of a build, if anything is. Somebody may go without boots: Cassiopeia does.
fn lacks(db: &Db, build: &Build) -> Option<&'static str> {
    let known = |id: &u32| db.item(*id).is_some();
    let parts = [
        ("items", build.core.len() == 3 && build.full.len() >= 4 && build.order.iter().all(known)),
        ("a starting item", !build.starters.is_empty()),
        ("runes", build.runes.as_ref().is_some_and(|runes| runes.selected_perk_ids.len() == 9)),
        ("spells", build.spells.ids.len() == 2),
        ("a skill order", build.skills.levels.as_ref().is_some_and(|levels| levels.len() == 18)),
    ];
    parts.iter().find(|(_, is_there)| !is_there).map(|(part, _)| *part)
}

/// Every champion, in every lane it is played in, with the engine of the app.
fn builds(db: &Db, problems: &mut Problems) {
    let mut without = Vec::new();
    for champion in db.champions() {
        for lane in &champion.positions {
            let (champion_id, role) = (champion.id.clone(), Some(lane.clone()));
            let request = ChampionRequest { champion_id, role, enemy_id: None, enemy_ids: Vec::new() };
            let ChampionAnswer { setup, .. } = champion_page(db, &request);
            if let Some(part) = setup.build.as_ref().map_or(Some("a build"), |build| lacks(db, build)) {
                without.push(format!("{} {lane} without {part}", champion.id));
            }
        }
    }
    problems.add("build that is not whole", without, 0);
}

fn price(item: &Item) -> Option<f64> {
    match item.gold.get("total")? {
        gamedata::GoldValue::Amount(price) => Some(*price),
        gamedata::GoldValue::Flag(_) => None,
    }
}

fn jumped(before: Option<f64>, now: Option<f64>) -> bool {
    let (Some(before), Some(now)) = (before, now) else { return before.is_some() };
    now > before * 2.0 || now < before / 2.0
}

fn compared(db: &Db, published: &Db, problems: &mut Problems) {
    let few = |of: usize, share: f64| (of as f64 * share) as usize;
    let gone = published.champions().iter().filter(|one| db.champion(&one.id).is_none());
    problems.add("published champion that is gone", gone.map(|one| one.id.clone()).collect(), 0);
    let gone = published.items().iter().filter(|one| db.item(one.id).is_none());
    problems.add("published item that is gone", gone.map(|one| one.name_en.clone()).collect(), few(published.items().len(), LOST));

    let champions: Vec<_> = published.champions().iter().filter_map(|one| Some((one, db.champion(&one.id)?))).collect();
    let lost = champions.iter().filter(|(was, is)| was.position_rates.is_some() && is.position_rates.is_none());
    problems.add("champion that lost its lanes", lost.map(|(was, _)| was.id.clone()).collect(), few(champions.len(), LOST));
    let moved = |was: &Champion, is: &Champion| was.stats.iter().any(|(stat, value)| jumped(Some(*value), is.stats.get(stat).copied()));
    let moved = champions.iter().filter(|(was, is)| moved(was, is)).map(|(was, _)| was.id.clone()).collect();
    problems.add("champion with a number that jumped", moved, few(champions.len(), JUMPED));

    let items: Vec<_> = published.items().iter().filter_map(|one| Some((one, db.item(one.id)?))).collect();
    let lost = items.iter().filter(|(was, is)| !was.features.flags.is_empty() && is.features.flags.is_empty());
    problems.add("item that lost its effects", lost.map(|(was, _)| was.name_en.clone()).collect(), few(items.len(), LOST));
    let moved = |was: &Item, is: &Item| {
        let stats = was.features.stats.iter().any(|(stat, value)| jumped(Some(*value), is.features.stats.get(stat).copied()));
        stats || jumped(price(was), price(is))
    };
    let moved = items.iter().filter(|(was, is)| moved(was, is)).map(|(was, _)| was.name_en.clone()).collect();
    problems.add("item with a number that jumped", moved, few(items.len(), JUMPED));
}

/// Why the database in `folder` may not go out; nothing when it may. `published`: what it takes the
/// place of, unless the owner said to let it pass.
pub fn judge(folder: &Path, published: Option<&Db>) -> Vec<String> {
    let db = Db::read(|file| std::fs::read_to_string(folder.join(file)).ok());
    let mut problems = Problems::default();
    if db.champions().is_empty() || db.items().is_empty() {
        return vec!["no champions or no items".into()];
    }
    whole(&db, folder, &mut problems);
    builds(&db, &mut problems);
    if let Some(published) = published {
        compared(&db, published, &mut problems);
    }
    problems.0
}
