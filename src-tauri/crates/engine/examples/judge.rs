//! Answers saved purchases, for whoever holds the engine against what people bought and won with:
//! `cargo run --release -p engine --example judge -- <base> <folder>`. For each `<name>.req` of the
//! folder it writes `<name>.esc`: a line has the purchase and the same one against five other
//! enemies, and gets the item the engine goes for in each.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use engine::builds::{plan, Match, Seat};
use engine::{is_finished_boots, Db};
use serde::Deserialize;

type Bags = BTreeMap<String, Vec<u32>>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Purchase {
    champion_id: String,
    role: String,
    enemy_id: Option<String>,
    enemy_ids: Vec<String>,
    enemy_items: Bags,
    ally_items: Bags,
    owned_items: Vec<u32>,
}

fn asked(one: Purchase) -> Match {
    let lane = |is: bool| is.then(|| one.role.clone());
    let enemies = one.enemy_ids.iter().map(|id| Seat {
        champion: id.clone(),
        lane: lane(one.enemy_id.as_ref() == Some(id)),
        items: one.enemy_items.get(id).cloned().unwrap_or_default(),
    });
    let allies = one.ally_items.iter().map(|(id, items)| Seat { champion: id.clone(), lane: None, items: items.clone() });
    Match {
        enemies: enemies.collect(),
        allies: allies.collect(),
        boots_wait: false,
        me: Seat { champion: one.champion_id, lane: Some(one.role), items: one.owned_items },
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [base, folder] = &args[..] else { panic!("judge <base> <folder>") };
    let db = Db::read(|file| fs::read_to_string(Path::new(base).join(file)).ok());
    let first = |one: Purchase| {
        let order = plan(&db, &asked(one)).order;
        order.iter().map(|choice| choice.id).find(|id| !is_finished_boots(&db, f64::from(*id))).unwrap_or(0)
    };
    for file in fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
        if file.extension().is_some_and(|extension| extension == "req") {
            let text = fs::read_to_string(&file).unwrap();
            let answers = text.lines().map(|line| {
                let both: Vec<Purchase> = serde_json::from_str(line).unwrap();
                let both: Vec<String> = both.into_iter().map(|one| first(one).to_string()).collect();
                if both.len() == 2 { both.join(" ") } else { format!("{} 0", both[0]) }
            });
            fs::write(file.with_extension("esc"), answers.collect::<Vec<_>>().join("\n")).unwrap();
        }
    }
}
