//! Asks the planner what a screen asked: for looking into a recommendation somebody reports, and for
//! timing. The question is a saved one, the one behind what a file of moments says was on screen
//! at a time of the match, or a champion.
//!
//! cargo run --release -p engine --example ask -- <question.json | moments.json [mm:ss] | champion [lane]> [threads]

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

use engine::plan::{effort, usual, ItemQuestion, ItemSeat, Plan};
use engine::Db;
use serde_json::Value;

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn base() -> PathBuf {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../resources/data");
    std::env::var_os("LOLDIFF_BASE").map_or(own, PathBuf::from)
}

fn seconds(clock: &str) -> Option<f64> {
    let (minutes, seconds) = clock.split_once(':')?;
    Some(minutes.parse::<f64>().ok()? * 60.0 + seconds.parse::<f64>().ok()?)
}

// The last one recorded by then: a recommendation that did not change is not recorded again, and
// one that answers the question before it says so instead of repeating it.
fn on_screen(moments: &[Value], until: f64) -> Option<Value> {
    let mut by_then = moments.iter().rev().filter(|moment| moment["t"].as_f64().is_some_and(|t| t <= until));
    by_then.find_map(|moment| moment["advice"].get("question").cloned())
}

fn question(args: &[String]) -> Result<ItemQuestion, Box<dyn Error>> {
    let what = args.first().ok_or("a question or a champion")?;
    if what.ends_with(".json") {
        let saved: Value = serde_json::from_str(&std::fs::read_to_string(what)?)?;
        let until = args.get(1).and_then(|clock| seconds(clock)).unwrap_or(f64::MAX);
        let asked = match saved["moments"].as_array() {
            Some(moments) => on_screen(moments, until).ok_or("no recommendation with its question by then")?,
            None => saved,
        };
        return Ok(serde_json::from_value(asked)?);
    }
    let me = ItemSeat { champion: Some(what.clone()), role: args.get(1).cloned(), ..ItemSeat::default() };
    Ok(ItemQuestion { me, ..ItemQuestion::default() })
}

fn told(db: &Db, plan: &Plan) {
    let name = |id: &u32| db.item(*id).map_or_else(|| id.to_string(), |item| item.name_en.clone());
    let names = |ids: &[u32]| ids.iter().map(name).collect::<Vec<_>>().join(" > ");
    println!("  {}", names(&plan.whole));
    if let Some(buy) = &plan.buy {
        println!("  now: {}", names(buy));
    }
    for id in &plan.whole {
        let why = plan.why.of(*id).iter();
        let why: Vec<String> = why.map(|reason| format!("{} {}", reason.key, serde_json::json!(reason.params))).collect();
        println!("    {}: {}", name(id), why.join("; "));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let threads = args.last().and_then(|text| text.parse().ok()).unwrap_or(8);
    args.retain(|arg| arg.parse::<usize>().is_err());
    let db = Db::read(|file| std::fs::read_to_string(base().join(file)).ok());
    let begun = Instant::now();
    let book = db.book().ok_or("the base has no sheets or no table of usual builds")?;
    println!("sheets read in {:.1?}", begun.elapsed());
    let (question, effort) = (question(&args)?, effort(threads));
    for round in ["first", "again"] {
        let begun = Instant::now();
        let plan = usual(&db, book, &question);
        println!("{round}: usual in {:.1?}", begun.elapsed());
        told(&db, &plan);
        let begun = Instant::now();
        let plan = Plan::advise(&db, book, &question, &effort);
        println!("worked out in {:.1?}, {} fights refused", begun.elapsed(), plan.refused);
        let begun = Instant::now();
        let plan = plan.explained(&db, book, &effort);
        println!("reasons in {:.1?}", begun.elapsed());
        told(&db, &plan);
    }
    Ok(())
}
