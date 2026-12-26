//! Asks what a screen asked: for looking into a recommendation somebody reports, and for timing. The
//! question is one of
//!
//! - a file of the folder `reports` or `failures` of the app: what somebody disagreed with, or what
//!   the engine failed at, which it will do again
//! - a saved question by itself
//! - a file of moments, and the time of the match it was on screen at
//! - a champion
//!
//! cargo run --release -p engine --example ask -- <file.json [mm:ss] | champion [lane]> [threads]

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

use engine::plan::{card, effort, usual, whole_card, Perks, Plan};
use engine::screens::{champion_page, draft_board, draft_focus, loading, match_screen, roles, Progress, ScreenRequest, WhyRequest};
use engine::{Db, EngineError};
use saved::{asked, Asked};
use serde_json::{json, Value};

#[path = "ask/saved.rs"]
mod saved;

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn base() -> PathBuf {
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../resources/data");
    std::env::var_os("LOLDIFF_BASE").map_or(own, PathBuf::from)
}

fn names(db: &Db, ids: &[u32]) -> String {
    let name = |id: &u32| db.item(*id).map_or_else(|| id.to_string(), |item| item.name_en.clone());
    ids.iter().map(name).collect::<Vec<_>>().join(", ")
}

fn page(db: &Db, perks: &Perks) -> String {
    let runes = || db.runes().trees.iter().flat_map(|tree| tree.slots.iter().flatten());
    let rune = |id: &u32| runes().find(|rune| rune.id == *id).map(|rune| rune.name_en.clone());
    let spell = |id: &u32| db.summoners().iter().find(|spell| spell.id == *id).map(|spell| spell.name_en.clone());
    let all = perks.runes.iter().chain(&perks.shards).map(|id| rune(id).unwrap_or_else(|| id.to_string()));
    all.chain(perks.spells.iter().filter_map(spell)).collect::<Vec<_>>().join(", ")
}

fn told(db: &Db, plan: &Plan) {
    println!("  {} ({})", page(db, &plan.perks), plan.perks.reason.unwrap_or_default());
    println!("  {}", plan.skills.order);
    println!("  {}", names(db, &plan.whole));
    if let Some(buy) = &plan.buy {
        println!("  now: {}", names(db, buy));
    }
    for id in &plan.whole {
        let why = plan.why.of(*id).iter();
        let why: Vec<String> = why.map(|reason| format!("{} {}", reason.key, json!(reason.params))).collect();
        println!("    {}: {}", names(db, &[*id]), why.join("; "));
    }
}

/// The answer of a whole screen, over as much of its recommendation as there is.
fn answered(db: &Db, screen: &ScreenRequest, plan: Option<&Plan>) -> Result<Value, EngineError> {
    let none = Plan { settled: true, reasoned: true, ..Plan::default() };
    Ok(match screen {
        ScreenRequest::Draft { request, history } => json!(draft_board(db, request, history)?),
        ScreenRequest::Focus { request, history } => json!(draft_focus(db, request, history, plan)?),
        ScreenRequest::Champion(request) => json!(champion_page(db, request, plan)?),
        ScreenRequest::Match(request) => json!(match_screen(db, request, plan.unwrap_or(&none))?),
        ScreenRequest::Loading(request) => json!(loading(db, request)?),
        ScreenRequest::Roles(request) => json!(roles(db, request)),
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let threads = args.last().and_then(|text| text.parse().ok()).unwrap_or(8);
    args.retain(|arg| arg.parse::<usize>().is_err());
    let db = Db::read(|file| std::fs::read_to_string(base().join(file)).ok());
    let (Asked { question, about, screen }, effort) = (asked(&args)?, effort(threads));
    let shown = |plan: Option<&Plan>| -> Result<(), EngineError> {
        let Some(screen) = &screen else { return Ok(()) };
        let answer = answered(&db, screen, plan)?;
        println!("the screen: {answer}");
        Ok(())
    };
    let Some(question) = question else { return Ok(shown(None)?) };
    let begun = Instant::now();
    let book = db.book().ok_or("the base has no sheets or no table of usual builds")?;
    println!("sheets read in {:.1?}", begun.elapsed());
    // Nobody chooses runes in a match, and a report says which there were.
    let brought = question.me.runes.is_some() || question.minute > 0.0;
    for round in ["first", "again"] {
        let begun = Instant::now();
        let mut plan = Plan { equipped: brought, ..usual(&db, book, &question) };
        println!("{round}: usual in {:.1?}", begun.elapsed());
        told(&db, &plan);
        shown(Some(&plan))?;
        while Progress::of(Some(&plan)) != Progress::Whole {
            let begun = Instant::now();
            plan = plan.further(&db, book, &effort).ok_or("nobody called it off")?;
            println!("{:?} in {:.1?}, {} fights refused", Progress::of(Some(&plan)), begun.elapsed(), plan.refused);
            shown(Some(&plan))?;
        }
        told(&db, &plan);
        let first = || WhyRequest { question: plan.asked(), order: plan.order.clone(), item: plan.order.first().copied() };
        let about = about.clone().unwrap_or_else(first);
        println!("\"?\" of {}: {}", names(&db, about.item.as_slice()), json!(card(&db, book, &about, &plan.why.numbers(&about.order))));
        let begun = Instant::now();
        let whole = whole_card(&db, book, &about, &effort).ok_or("nobody called it off")?;
        println!("whole in {:.1?}: {}", begun.elapsed(), json!(whole));
    }
    Ok(())
}
