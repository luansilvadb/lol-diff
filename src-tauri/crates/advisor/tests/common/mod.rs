//! Made-up items and judges: no champion, only the shapes a principle needs.

#![allow(dead_code, unused_imports)]

mod drawn;

use std::collections::BTreeMap;

use advisor::{Catalog, Config, Deadly, Held, Judge, Lane, Player, Request, Scene, Situation};
use gamedata::gear::{Category, Gear, GearStat, ItemSheet, Limit};

pub use drawn::{drawn, Draw};

pub const BOOTS: u32 = 1001;

/// Where the builders leave the sheets of the items.
pub const GEAR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/gear/gear.json");

/// A real `gear.json`. A test that lacks it fails: one that passes for want of its data has proven
/// nothing.
pub fn real_gear(path: &str) -> Gear {
    let text = std::fs::read_to_string(path).unwrap_or_else(|why| {
        panic!("{path} is missing ({why}). Make it at the root of the project: `npm run fetch-data -- --local`, then copy resources/data/gear.json to src-tauri/target/gear/gear.json")
    });
    serde_json::from_str(&text).unwrap_or_else(|why| panic!("{path}: {why}"))
}

/// A finished item bought whole.
pub fn item(id: u32, price: u32) -> ItemSheet {
    ItemSheet {
        id,
        name: format!("item {id}"),
        category: Category::Legendary,
        price,
        combine: price,
        ..ItemSheet::default()
    }
}

pub fn part(id: u32, price: u32) -> ItemSheet {
    ItemSheet {
        category: Category::Component,
        ..item(id, price)
    }
}

/// A finished item made of `parts`, each given as (id, price).
pub fn made(id: u32, price: u32, parts: &[(u32, u32)]) -> ItemSheet {
    let inside: u32 = parts.iter().map(|p| p.1).sum();
    ItemSheet {
        combine: price - inside,
        from: parts.iter().map(|p| p.0).collect(),
        ..item(id, price)
    }
}

pub fn group(mut sheet: ItemSheet, name: &str) -> ItemSheet {
    sheet.limits.push(Limit {
        group: name.to_string(),
        max: 1,
    });
    sheet
}

fn shoe(mut sheet: ItemSheet, speed: f64) -> ItemSheet {
    sheet.stats.insert(GearStat::MoveSpeed, speed);
    group(sheet, "Boots")
}

pub fn basic_boots() -> ItemSheet {
    shoe(part(BOOTS, 300), 25.0)
}

pub fn boots(id: u32) -> ItemSheet {
    let sheet = ItemSheet {
        category: Category::Boots,
        ..made(id, 1100, &[(BOOTS, 300)])
    };
    shoe(sheet, 45.0)
}

pub fn catalog(sheets: Vec<ItemSheet>) -> Catalog {
    Catalog::new(&sheets)
}

/// A mid laner at `minute` with `gold` unspent and the average earned so far times `pace`.
/// The plans are about prices, stacks and company, by judges that pay the same in every scene. A
/// new measurement of how deadly fights are must not turn them around.
const DEADLY: Deadly = [[0.17; 3], [0.32; 3], [0.45; 3]];

pub fn request(minute: f64, gold: f64, pace: f64) -> Request {
    let usual = advisor::economy::income::gold_at(Lane::Middle, minute);
    Request {
        player: Player {
            lane: Lane::Middle,
            minute,
            gold,
            earned: (usual * pace).max(gold),
            ..Player::default()
        },
        in_base: true,
        situation: Situation {
            deadly: DEADLY,
            ..Situation::default()
        },
        ..Request::default()
    }
}

pub fn config() -> Config {
    Config {
        threads: 2,
        ..Config::default()
    }
}

/// A judge written as a function of the inventory.
pub struct By<F>(pub F);

impl<F: Fn(&Held, Scene, f64) -> f64 + Sync> Judge for By<F> {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        (self.0)(held, scene, minute)
    }
}

/// Every item adds its own number of seconds.
pub fn sum(worth: &[(u32, f64)]) -> By<impl Fn(&Held, Scene, f64) -> f64 + Sync> {
    let worth: BTreeMap<u32, f64> = worth.iter().copied().collect();
    By(move |held: &Held, _, _| {
        held.items()
            .iter()
            .filter_map(|i| worth.get(&i.id))
            .sum::<f64>()
    })
}
