//! The usual builds, fought with. The simulator refuses a fight it cannot run, which is a fault in
//! the sheet of a champion or an item, and the app would go on with a worse answer and tell nobody.

use ::engine::plan::{effort, Book, ItemQuestion, ItemSeat, LastPlan, Plan};
use ::engine::Db;

use super::across::across;
use super::{guarded, EngineFailure};

/// A match early on, halfway and late: most of the items of a build are held in one of them.
const MINUTES: [f64; 3] = [6.0, 14.0, 24.0];

// Right after a purchase the planner keeps to the path it had, and only weighs it: a few fights for
// what a search takes thousands of.
fn question(champion: &str, lane: &str, order: &[u32], minute: f64) -> ItemQuestion {
    let previous = LastPlan { order: order.to_vec(), minute, ..LastPlan::default() };
    ItemQuestion {
        minute,
        me: ItemSeat { champion: Some(champion.into()), role: Some(lane.into()), ..ItemSeat::default() },
        last_purchase: Some(minute),
        previous: Some(previous),
        ..ItemQuestion::default()
    }
}

fn problem(db: &Db, book: &Book, champion: &str, lane: &str, order: &[u32]) -> Option<String> {
    let work = effort(1);
    let ask = |minute: f64| {
        let question = question(champion, lane, order, minute);
        guarded(|| Ok::<_, String>(Plan::advise(db, book, &question, &work)))
    };
    MINUTES.into_iter().find_map(|minute| match ask(minute) {
        Err(reason) => Some(reason),
        Ok(plan) if plan.buy.is_none() => Some("the planner has no answer".into()),
        Ok(plan) if plan.refused > 0 => Some(format!("the simulator refused {} fights", plan.refused)),
        Ok(_) => None,
    })
}

/// How many builds were tried, and what is wrong with some.
pub(super) fn check(db: &Db, book: &Book) -> (u32, Vec<EngineFailure>) {
    // A champion the database lacks is the rules' to say.
    let builds = book.typical.builds.iter().filter(|(id, _)| db.champion(id).is_some());
    let builds: Vec<_> = builds.flat_map(|(id, lanes)| lanes.iter().map(move |(lane, build)| (id, lane, build))).collect();
    let problems = across(&builds, |(id, lane, build)| problem(db, book, id, lane, &build.order));
    let failure = |((id, lane, _), reason): (&(&String, &String, _), String)| EngineFailure {
        champion: Some(id.to_string()),
        role: Some(lane.to_string()),
        enemy: None,
        reason,
    };
    let failures = builds.iter().zip(problems).filter_map(|(build, problem)| Some(failure((build, problem?)))).collect();
    (builds.len() as u32, failures)
}
