//! The old item engine beside the new one: every champion in its main lane against four teams, and
//! how many seconds of fighting the simulator gives each build. Goes away with the old engine.
//!
//! cargo run --release -p engine --example compare -- [workers] [champions]
//!
//! Some seven hundred recommendations: minutes on most of the processor, which is what it takes
//! unless told how many workers to use.
//! All of it goes to target/auditoria/lado-a-lado.json, and the 40 champions and teams the two
//! disagree on most to lado-a-lado.txt.

mod report;
mod teams;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use coach::{Config, Effort};
use engine::old_items::recommend_build;
use engine::plan::{Book, ItemQuestion, ItemSeat, Plan};
use engine::{BuildRequest, Db};
use report::Row;
use serde_json::json;
use teams::{main_lane, teams, Team, LANES};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// A third of the work of the app's own answers: there are seven hundred to make, and the order they
/// give is the full one's to within a few parts in a hundred.
const BUDGET: usize = 1500;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The old engine's order of finished items. It knows the enemies and not my own team.
fn old_order(db: &Db, champion: &str, lane: &str, team: &Team) -> Result<Vec<u32>, Box<dyn Error>> {
    let across = LANES.iter().position(|of| *of == lane).and_then(|at| team.champions.get(at));
    let request: BuildRequest = serde_json::from_value(json!({
        "championId": champion, "role": lane, "enemyId": across, "enemyIds": team.champions,
    }))?;
    Ok(recommend_build(db, &request)?.order)
}

fn row(db: &Db, book: &Book, champion: &str, allies: &Team, team: &Team) -> Option<Row> {
    let lane = main_lane(db.champion(champion)?)?;
    let seat = |(lane, id): (&&str, &String)| ItemSeat {
        champion: Some(id.clone()),
        role: Some(lane.to_string()),
        ..ItemSeat::default()
    };
    let others = LANES.iter().zip(&allies.champions).filter(|(of, _)| **of != lane);
    let question = ItemQuestion {
        me: seat((&lane, &champion.to_string())),
        allies: others.map(seat).collect(),
        enemies: LANES.iter().zip(&team.champions).map(seat).collect(),
        ..ItemQuestion::default()
    };
    let planner = Config { threads: 1, budget: BUDGET, ..Config::default() };
    let effort = Effort { planner, ..Effort::default() };
    let mut new = Plan::advise(db, book, &question, &effort).order;
    let mut old = old_order(db, champion, lane, team).ok()?;
    // As many items each, so that neither wins by having one more.
    let places = new.len().min(old.len());
    new.truncate(places);
    old.truncate(places);
    let worth = book.weigh(&question, &effort, &[old.clone(), new.clone()])?;
    let [old_seconds, new_seconds] = worth[..] else { return None };
    Some(Row { champion: champion.into(), lane: lane.into(), team: team.name.into(), old, new, old_seconds, new_seconds })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut numbers = std::env::args().skip(1).filter_map(|arg| arg.parse::<usize>().ok());
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let workers = numbers.next().unwrap_or(cores * 5 / 6).max(1);
    let base = std::env::var_os("LOLDIFF_BASE").map_or_else(|| root().join("../resources/data"), PathBuf::from);
    let db = Db::read(|file| std::fs::read_to_string(base.join(file)).ok());
    let book = db.book().ok_or("the base has no sheets or no table of usual builds")?;
    let teams = teams(&db);
    let all = db.champions().iter().take(numbers.next().unwrap_or(usize::MAX));
    let pairs: Vec<(&str, &Team)> = all.flat_map(|c| teams.iter().map(|team| (c.id.as_str(), team))).collect();
    let (begun, next) = (Instant::now(), AtomicUsize::new(0));
    let work = || {
        let mut done = Vec::new();
        while let Some((champion, team)) = pairs.get(next.fetch_add(1, Ordering::Relaxed)) {
            done.extend(row(&db, book, champion, &teams[0], team));
        }
        done
    };
    let mut rows: Vec<Row> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        threads.into_iter().flat_map(|thread| thread.join().unwrap_or_default()).collect()
    });
    rows.sort_by(|a, b| (&a.champion, &a.team).cmp(&(&b.champion, &b.team)));
    println!("{} of {} compared in {:.0?}", rows.len(), pairs.len(), begun.elapsed());
    let names = std::fs::read_to_string(base.join("texts/pt-BR.json")).unwrap_or_default();
    report::write(&root().join("target/auditoria"), &teams, &rows, &names)
}
