//! The sheets of the workspace and the arithmetic every hand calculation shares.

#![allow(dead_code, unused_imports)] // Each test file uses its own part.

mod look;
mod settled;

use std::sync::OnceLock;

use combat::{simulate, Ability, Aim, DamageType, Effect, Fighter, Formula, PacketEffect, Scene, Stats, Strike};
use fighters::{prepare, worth, Person, Sheets};
pub use look::{flat, given_back, key, later, plain, pressed, raised, triggered};
pub use settled::settled;

/// `LOLDIFF_SHEETS` is another folder of `kits/` and `gear/` than target, as it is for the coach: new
/// sheets are tried before they take the place of the ones in use.
fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let workspace = format!("{}/../..", env!("CARGO_MANIFEST_DIR"));
    let sheet = path.strip_prefix("target/");
    let path = match (sheet, std::env::var("LOLDIFF_SHEETS")) {
        (Some(sheet), Ok(folder)) => format!("{folder}/{sheet}"),
        _ => format!("{workspace}/{path}"),
    };
    let bytes = std::fs::read(&path).unwrap_or_else(|why| {
        let how = match sheet.and_then(|sheet| Some((sheet, sheet.rsplit('/').next()?))) {
            Some((sheet, name)) => format!("`npm run fetch-data -- --local`, then copy resources/data/{name} to src-tauri/target/{sheet}"),
            None => "`npm run fetch-data`".to_string(),
        };
        panic!("{path} is missing ({why}). Make it at the root of the project: {how}")
    });
    serde_json::from_slice(&bytes).unwrap_or_else(|why| panic!("{path}: {why}"))
}

pub fn sheets() -> &'static Sheets {
    static SHEETS: OnceLock<Sheets> = OnceLock::new();
    SHEETS.get_or_init(|| {
        let champions: Vec<gamedata::Champion> = read("../resources/data/champions.json");
        Sheets::new(&champions, read("target/kits/kits.json"), read("target/gear/gear.json"))
    })
}

/// The champions and their sheets, for what takes one apart.
pub fn read_kits() -> (Vec<gamedata::Champion>, gamedata::Kits) {
    (read("../resources/data/champions.json"), read("target/kits/kits.json"))
}

pub fn read_gear() -> gamedata::gear::Gear {
    read("target/gear/gear.json")
}

/// Runs `check` on all of them over a few threads: the simulator is slow without optimizations.
pub fn each<T: Sync>(all: &[T], check: impl Fn(&T) + Sync) {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(4));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(one) = all.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    check(one);
                }
            });
        }
    });
}

pub fn person(champion: &str, level: u8) -> Person {
    Person { champion: champion.into(), level, minute: f64::from(level) * 1.6, alone: true, ..Default::default() }
}

/// The ranks an ordinary player has at 11 after taking Q, then the key named second.
pub fn at_11(champion: &str) -> Person {
    Person { ranks: Some([5, 1, 3, 2]), ..person(champion, 11) }
}

pub fn item(name: &str) -> (u32, f64) {
    let named = |item: &&gamedata::gear::ItemSheet| item.name == name;
    (sheets().items().find(named).unwrap_or_else(|| panic!("no item called {name}")).id, 0.0)
}

pub fn fighter(person: &Person, items: &[&str]) -> Fighter {
    let held: Vec<(u32, f64)> = items.iter().map(|name| item(name)).collect();
    prepare(sheets(), person).expect("the champion has a sheet").with(&held)
}

/// What a stat that grows is worth at 11: ten levels, the last ones worth more than the first.
pub const TEN_LEVELS: f64 = 10.0 * (0.7025 + 0.0175 * 10.0);

/// 3000 health of which 1200 are bonus, 100 armor and 50 magic resistance.
pub fn target() -> Stats {
    Stats {
        health: 3000.0,
        base_health: 1800.0,
        armor: 100.0,
        base_armor: 60.0,
        magic_resist: 50.0,
        base_magic_resist: 40.0,
        ..Stats::default()
    }
}

/// `amount` of the fighter's on the target.
pub fn on(fighter: &Fighter, amount: &Formula) -> f64 {
    worth(amount, &fighter.stats, &target())
}

/// What an ability deals to the target in one use, by kind, before resistances.
pub fn cast(fighter: &Fighter, ability: &Ability) -> [f64; 3] {
    let mut dealt = [0.0; 3];
    for packet in ability.packets.iter().filter(|packet| packet.aim == Aim::Enemy) {
        if let PacketEffect::Damage(kind) = packet.effect {
            dealt[place(kind)] += on(fighter, &packet.amount);
        }
    }
    dealt
}

pub fn struck(fighter: &Fighter, hits: &[Strike]) -> [f64; 3] {
    let mut dealt = [0.0; 3];
    hits.iter().for_each(|hit| dealt[place(hit.kind)] += on(fighter, &hit.damage));
    dealt
}

/// Physical, magic, true.
fn place(kind: DamageType) -> usize {
    match kind {
        DamageType::Physical => 0,
        DamageType::Magic => 1,
        DamageType::True => 2,
    }
}

/// After the resistances of the target, with nothing that pierces them.
pub fn after([physical, magic, pure]: [f64; 3]) -> f64 {
    physical * 100.0 / 200.0 + magic * 100.0 / 150.0 + pure
}

pub fn on_hits(fighter: &Fighter) -> [f64; 3] {
    let hits: Vec<Strike> = fighter
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::OnHit { kind, damage } => Some(Strike { kind: *kind, damage: damage.clone(), crit: false }),
            _ => None,
        })
        .collect();
    struck(fighter, &hits)
}

/// Damage a second the simulator gives the fighter's attacks alone, once in reach of a target
/// that stands still: from the time it takes to deal with 350 more health. The times of this scene
/// are as measured, without the short trade a lane mixes in, and both fights end well before the
/// 30 s past which the simulator stops and only estimates what is left.
pub fn attacking(fighter: &Fighter, armor: f64) -> f64 {
    let bare = Fighter { abilities: Vec::new(), ..fighter.clone() };
    let seconds = |health: f64| {
        let stats =
            Stats { health, base_health: health, armor, base_armor: armor, move_speed: 330.0, ..Stats::default() };
        let still = Fighter { stats, level: 11, ..Fighter::default() };
        let sides = (std::slice::from_ref(&bare), std::slice::from_ref(&still));
        simulate(Scene::TeamFight, sides.0, sides.1).expect("both sides stand").time_to_kill
    };
    350.0 / (seconds(750.0) - seconds(400.0))
}

#[track_caller]
pub fn close(found: f64, wanted: f64) {
    let off = (found - wanted).abs() / wanted.abs().max(1.0);
    assert!(off < 0.005, "found {found:.3}, by hand {wanted:.3}");
}
