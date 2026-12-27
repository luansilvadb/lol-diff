//! Three champions of the middle lane of the test database, as strong as each other but for what a
//! test says.

use coach::draft::Draft;
use coach::Lane;
use engine::{suggest_counters, CounterPick, CounterQuery, Db};

use crate::common::strengths::{team, Hand};

pub fn hand() -> Hand {
    ["Ahri", "Syndra", "Orianna"].iter().fold(Hand::new(), |hand, id| hand.with(id, Lane::Middle, 0.0, 0.0))
}

pub fn middle<'a>(enemies: &[(&str, Lane)]) -> CounterQuery<'a> {
    let draft = Draft { lane: Lane::Middle, enemies: team(enemies), ..Draft::default() };
    CounterQuery { draft, role: "MIDDLE", ..CounterQuery::default() }
}

pub fn suggest(db: &Db, query: &CounterQuery) -> Vec<CounterPick> {
    suggest_counters(db, query).unwrap()
}

pub fn of(picks: &[CounterPick], id: &str) -> CounterPick {
    picks.iter().find(|pick| pick.id == id).cloned().unwrap_or_else(|| panic!("no {id}"))
}

pub fn ids(picks: &[CounterPick]) -> Vec<&str> {
    picks.iter().map(|pick| pick.id.as_str()).collect()
}

pub fn keys(pick: &CounterPick) -> Vec<&str> {
    pick.reasons.iter().map(|reason| reason.key.as_str()).collect()
}
