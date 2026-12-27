//! The rules of the game on runes, shards, summoner spells and ability points, written apart from
//! the code that has to keep them.

use std::collections::BTreeMap;

use coach::{Lane, Page};
use gamedata::Champion;

use super::World;

const FLASH: u32 = 4;
const SMITE: u32 = 11;
/// Heal, Ghost, Barrier, Exhaust, Ignite, Cleanse and Teleport.
const OTHERS: [u32; 7] = [7, 6, 21, 3, 14, 1, 12];
pub const SHARDS: [[u32; 3]; 3] = [[5008, 5005, 5007], [5008, 5010, 5001], [5011, 5013, 5001]];

/// Everybody brings `flash`, but the few nobody plays with it: they bring two of the others.
pub fn check_page(world: &World, who: &str, lane: Lane, page: &Page, flash: bool) {
    let place = |id: &u32| {
        let rune = world.gear.runes.iter().find(|rune| rune.id == *id);
        let rune = rune.unwrap_or_else(|| panic!("{who}: no rune {id}"));
        (rune.tree, rune.row)
    };
    let places: Vec<(u32, u8)> = page.runes.iter().map(place).collect();
    let [first, second] = page.trees;
    assert_ne!(first, second, "{who}");
    let rows: Vec<u8> = places.iter().map(|(_, row)| *row).collect();
    assert_eq!(rows[..4], [0, 1, 2, 3], "{who}: {:?}", page.runes);
    assert!(places[..4].iter().all(|(tree, _)| *tree == first), "{who}");
    assert_eq!(places.len(), 6, "{who}");
    assert!(places[4..].iter().all(|(tree, _)| *tree == second), "{who}");
    assert!(0 < rows[4] && rows[4] < rows[5], "{who}: {rows:?}");
    assert_eq!(page.shards.len(), 3, "{who}");
    for (shard, row) in page.shards.iter().zip(SHARDS) {
        assert!(row.contains(shard), "{who}: {:?}", page.shards);
    }
    assert_eq!(page.spells.len(), 2, "{who}");
    let [one, two] = [page.spells[0], page.spells[1]];
    assert_ne!(one, two, "{who}");
    assert_eq!(
        [one, two].contains(&FLASH),
        flash,
        "{who}: {:?}",
        page.spells
    );
    let smites = lane == Lane::Jungle;
    assert_eq!(
        [one, two].contains(&SMITE),
        smites,
        "{who} in {lane:?}: {:?}",
        page.spells
    );
    let known = |id: &u32| [FLASH, SMITE].contains(id) || OTHERS.contains(id);
    assert!(
        [one, two].iter().all(known),
        "{who} in {lane:?}: {:?}",
        page.spells
    );
}

/// An order from the first level, point by point, as the client would let it be done.
pub fn check_order(champion: &Champion, order: &str) {
    let who = &champion.id;
    let most = |key: char| -> usize {
        let spell = champion.spells.iter().find(|s| s.key.starts_with(key));
        spell.map_or(0, |spell| spell.maxrank as usize)
    };
    let basic: usize = "QWE".chars().map(most).sum();
    let ultimate = most('R');
    // Someone whose R has as many ranks as the rest puts points in it as in any other.
    let ordinary = |key: char| key != 'R' || ultimate > 4;
    let mut ranks = BTreeMap::new();
    for (at, key) in order.chars().enumerate() {
        let level = at + 1;
        let rank = ranks.entry(key).or_insert(0);
        *rank += 1;
        if ordinary(key) {
            assert!(2 * *rank - 1 <= level, "{who}: {order}, {key} at {level}");
            assert!(*rank <= most(key), "{who}: {order}, {key}");
        } else {
            assert!([6, 11, 16].contains(&level), "{who}: {order}, R at {level}");
        }
    }
    assert_eq!(order.len(), 18, "{who}: {order}");
    // The ultimate takes a point as soon as it can, from whoever has to pay for it.
    let paid = (3..=4).contains(&ultimate) && basic < 18;
    if paid {
        assert_eq!(ranks.get(&'R'), Some(&3), "{who}: {order}");
    }
}
