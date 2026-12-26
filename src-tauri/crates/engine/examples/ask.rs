//! Asks what a screen asked: for looking into a recommendation somebody reports, and for timing. The
//! question is one of
//!
//! - a file of the folder `reports` or `failures` of the app: what somebody disagreed with, or what
//!   the engine failed at
//! - a saved question by itself
//! - a file of moments, and the time of the match it was on screen at
//! - a champion
//!
//! cargo run --release -p engine --example ask -- <file.json [mm:ss] | champion [lane]> [threads]

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

use engine::plan::{card, effort, usual, whole_card, ItemQuestion, ItemSeat, Perks, Plan};
use engine::screens::{Progress, WhyRequest};
use engine::Db;
use serde_json::{json, Value};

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

// The app writes a question as what changed from the one before (core/history/moments/changes.ts):
// null for what is gone, and a list by the places that changed.
fn change(value: &mut Value, changed: &Value) {
    let Value::Object(changed) = changed else {
        *value = changed.clone();
        return;
    };
    for (key, new) in changed {
        let place = match &mut *value {
            Value::Array(list) => key.parse().ok().and_then(|at: usize| list.get_mut(at)),
            Value::Object(map) if new.is_null() => {
                map.remove(key);
                None
            }
            Value::Object(map) => Some(map.entry(key.as_str()).or_insert(Value::Null)),
            _ => None,
        };
        match place {
            Some(old) if old.is_null() => *old = new.clone(),
            Some(old) => change(old, new),
            None => {}
        }
    }
}

// The last one recorded by then: a recommendation that did not change is not recorded again, and
// one that answers the question before it says so instead of repeating it.
fn on_screen(moments: &[Value], until: f64) -> Option<Value> {
    let by_then = moments.iter().filter(|moment| moment["t"].as_f64().is_some_and(|t| t <= until));
    by_then.fold(None, |last: Option<Value>, moment| {
        let advice = &moment["advice"];
        match (advice.get("question"), advice.get("changed"), last) {
            (Some(question), _, _) => Some(question.clone()),
            (None, Some(changed), Some(mut last)) => {
                change(&mut last, changed);
                Some(last)
            }
            (_, _, last) => last,
        }
    })
}

/// What is asked and, of a report, the item it is about and what was on screen.
struct Asked {
    question: ItemQuestion,
    about: Option<WhyRequest>,
}

fn asked(args: &[String]) -> Result<Asked, Box<dyn Error>> {
    let what = args.first().ok_or("a file or a champion")?;
    if !what.ends_with(".json") {
        let me = ItemSeat { champion: Some(what.clone()), role: args.get(1).cloned(), ..ItemSeat::default() };
        return Ok(Asked { question: ItemQuestion { me, ..ItemQuestion::default() }, about: None });
    }
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(what)?)?;
    for said in ["note", "error"] {
        if let Some(text) = saved[said].as_str().filter(|text| !text.is_empty()) {
            println!("{said}: {text}");
        }
    }
    if saved["base"].is_object() {
        println!("base: {}", saved["base"]);
    }
    if saved["request"].is_object() {
        let about: WhyRequest = serde_json::from_value(saved["request"].clone())?;
        return Ok(Asked { question: about.question.clone(), about: Some(about) });
    }
    let until = args.get(1).and_then(|clock| seconds(clock)).unwrap_or(f64::MAX);
    let question = match (saved["moments"].as_array(), saved.get("question")) {
        (Some(moments), _) => on_screen(moments, until).ok_or("no recommendation with its question by then")?,
        (None, Some(question)) => question.clone(),
        (None, None) => saved,
    };
    Ok(Asked { question: serde_json::from_value(question)?, about: None })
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

fn main() -> Result<(), Box<dyn Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let threads = args.last().and_then(|text| text.parse().ok()).unwrap_or(8);
    args.retain(|arg| arg.parse::<usize>().is_err());
    let db = Db::read(|file| std::fs::read_to_string(base().join(file)).ok());
    let begun = Instant::now();
    let book = db.book().ok_or("the base has no sheets or no table of usual builds")?;
    println!("sheets read in {:.1?}", begun.elapsed());
    let (Asked { question, about }, effort) = (asked(&args)?, effort(threads));
    // Nobody chooses runes in a match, and a report says which there were.
    let brought = question.me.runes.is_some() || question.minute > 0.0;
    for round in ["first", "again"] {
        let begun = Instant::now();
        let mut plan = Plan { equipped: brought, ..usual(&db, book, &question) };
        println!("{round}: usual in {:.1?}", begun.elapsed());
        told(&db, &plan);
        while Progress::of(Some(&plan)) != Progress::Whole {
            let begun = Instant::now();
            plan = plan.further(&db, book, &effort).ok_or("nobody called it off")?;
            println!("{:?} in {:.1?}, {} fights refused", Progress::of(Some(&plan)), begun.elapsed(), plan.refused);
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
