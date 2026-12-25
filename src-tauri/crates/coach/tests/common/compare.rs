//! The same match with and without one thing.

use coach::{Match, Seat};
use fighters::Sheets;
use gamedata::gear::{Category, ItemSheet};
use gamedata::Champion;

use super::{team, worth, Draw, World, LANES};

pub fn finished(world: &World) -> impl Iterator<Item = &ItemSheet> {
    let items = world.gear.items.iter();
    items.filter(|item| item.category == Category::Legendary && !item.ranged_only)
}

/// The world with every item changed by `change`.
pub fn altered(world: &World, change: impl Fn(&mut ItemSheet)) -> World {
    let mut gear = world.gear.clone();
    gear.items.iter_mut().for_each(change);
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/kits/kits.json"
    ));
    let kits = serde_json::from_str(&text.expect("kits.json")).expect("kits.json");
    World {
        champions: world.champions.clone(),
        sheets: Sheets::new(&world.champions, kits, gear.clone()),
        gear,
        typical: world.typical.clone(),
    }
}

pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Holds on the whole, and for five in six of those drawn: in a few matches the thing hardly
/// matters either way.
pub fn holds(name: &str, drawn: &[(String, f64, f64)]) {
    let more: Vec<f64> = drawn.iter().map(|(_, there, here)| there - here).collect();
    let right = more.iter().filter(|m| **m > 0.0).count();
    for (who, there, here) in drawn {
        println!("{name}: {who}: {there:.3} where it should, {here:.3} where not");
    }
    assert!(mean(&more) > 0.0, "{name}: {:.3} on average", mean(&more));
    assert!(
        6 * right >= 5 * drawn.len(),
        "{name}: only {right} of {}",
        drawn.len()
    );
}

pub fn me(world: &World, draw: &mut Draw, keep: impl Fn(&Champion) -> bool) -> Seat {
    let mut seats = team(world, draw, keep);
    seats.swap_remove(draw.below(LANES.len()))
}

pub fn allies(world: &World, draw: &mut Draw, me: &Seat) -> Vec<Seat> {
    let mut seats = team(world, draw, |_| true);
    seats.retain(|seat| seat.lane != me.lane);
    seats
}

/// Seconds that what `other` lacks is worth, averaged over `ids`.
pub fn alone(world: &World, other: &World, known: &Match, ids: &[u32]) -> f64 {
    mean(&worth(world, known, ids)) - mean(&worth(other, known, ids))
}
