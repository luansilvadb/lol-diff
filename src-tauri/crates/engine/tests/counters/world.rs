//! Three champions of the middle lane of the test database, all the same but for what a test says.

use coach::draft::{Draft, Taken};
use coach::Lane;
use engine::{suggest_counters, CounterPick, CounterQuery, Db};

use crate::common::pairs::Hand;

pub const ALIKE: [f64; 3] = [0.0; 3];

pub fn hand() -> Hand {
    ["Ahri", "Syndra", "Orianna"].iter().fold(Hand::new(), |hand, id| hand.with(id, "MIDDLE", ALIKE))
}

pub fn middle<'a>(enemies: &[(&str, Lane)]) -> CounterQuery<'a> {
    let enemies = enemies.iter().map(|(id, lane)| Taken { champion: id.to_string(), lane: Some(*lane) }).collect();
    let draft = Draft { lane: Lane::Middle, enemies, ..Draft::default() };
    CounterQuery { draft, role: "MIDDLE", ..CounterQuery::default() }
}

pub fn suggest(db: &Db, query: &CounterQuery) -> Vec<CounterPick> {
    suggest_counters(db, query).unwrap()
}

pub fn ids(picks: &[CounterPick]) -> Vec<&str> {
    picks.iter().map(|pick| pick.id.as_str()).collect()
}

pub fn keys(pick: &CounterPick) -> Vec<&str> {
    pick.reasons.iter().map(|reason| reason.key.as_str()).collect()
}
