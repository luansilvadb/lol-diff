//! Whatever is bought off the path, the build that is told keeps a target for every open place.

use advisor::{advise, Apart, Owned, Places};

use crate::common::*;

/// A match in which whatever is bought is off the path, one thing after the other.
fn strays(seed: u64) {
    let mut draw = Draw(seed.wrapping_mul(2_654_435_761) | 1);
    let half = |id: u32| 100 + id;
    let mut sheets: Vec<_> = (1..=12).map(|id| part(half(id), 1500)).collect();
    sheets.extend((1..=12).map(|id| made(id, 3000, &[(half(id), 1500)])));
    let shelf = catalog(sheets);
    let worth: Vec<(u32, f64)> = (1..=12).map(|id| (id, draw.between(1.0, 30.0))).collect();
    let judge = sum(&worth);
    let mut pairs = |count: usize| {
        let pair = |_| {
            let one = draw.between(1.0, 13.0) as u32;
            let other = draw.between(1.0, 13.0) as u32;
            (one.min(other), one.max(other))
        };
        Apart((0..count).map(pair).filter(|(a, b)| a != b).collect())
    };
    let apart = pairs(8);
    let listed = (0..2).map(|_| (0..4).map(|_| draw.between(1.0, 13.0) as u32).collect());
    let places = Places {
        of: listed.collect(),
        ..Places::default()
    };
    let mut asked = request(0.0, 500.0, 1.0);
    (asked.apart, asked.places) = (apart, places);
    let mut before = advise(&shelf, &judge, &asked, &config());
    let mut owned: Vec<u32> = Vec::new();
    for step in 1..=6 {
        let off: Vec<u32> = (1..=12)
            .filter(|id| !before.order.contains(id) && !owned.contains(id))
            .collect();
        let bought = off[draw.between(0.0, off.len() as f64) as usize];
        // A part first, of what is next or of what was never asked for, then a whole item.
        let next = before.order[0];
        owned.push(match step % 3 {
            1 => half(next),
            2 => half(bought),
            _ => bought,
        });
        let minute = f64::from(step) * 6.0;
        let mut again = request(minute, 500.0, 1.0);
        (again.apart, again.places) = (asked.apart.clone(), asked.places.clone());
        again.previous = Some(before.previous.clone());
        again.player.owned = owned
            .iter()
            .map(|&id| Owned { id, since: minute })
            .collect();
        let after = advise(&shelf, &judge, &again, &config());
        // A finished item takes a place, whoever it was.
        let taken = owned.iter().filter(|&&id| id <= 12).count();
        let open = before.order.len().min(5 - taken);
        assert!(
            after.order.len() >= open,
            "seed {seed}, {owned:?}: {:?}",
            after.order
        );
        before = after;
    }
}

#[test]
fn a_build_never_shrinks_for_what_was_bought_off_it() {
    (0..24).for_each(strays);
}
