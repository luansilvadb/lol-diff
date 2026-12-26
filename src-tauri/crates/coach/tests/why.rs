//! What an item is said to be there for has to add up.

mod common;

use coach::{advise_with, why, why_all, Match};
use common::{effort, midgame, team, world, Draw, World};

fn drawn(world: &World, seed: u64) -> Match {
    let mut draw = Draw::new(seed);
    let mine = team(world, &mut draw, |_| true);
    let theirs = team(world, &mut draw, |_| true);
    let at = draw.below(mine.len());
    let (me, mut rest) = (mine[at].clone(), mine);
    rest.remove(at);
    midgame(me, rest, theirs)
}

#[test]
fn every_item_of_an_answer_is_told_apart() {
    let Some(world) = world() else { return };
    let (sheets, table, effort) = (&world.sheets, &world.typical, effort());
    for seed in 0..3 {
        let known = drawn(world, 60 + seed);
        let answer = advise_with(sheets, table, &known, &effort).expect("a sheet");
        let order = &answer.order;
        let all = why_all(sheets, table, &known, order, order, &effort).expect("a sheet");
        let mut told = 0;
        for &item in &answer.order {
            let Some(why) = why(sheets, table, &known, &answer.order, item, &effort) else {
                continue;
            };
            assert_eq!(all.get(told), Some(&why), "asked together and alone");
            told += 1;
            let sum = why.scenes.iter().sum::<f64>() + why.walking;
            assert!((why.gain - sum).abs() < 1e-9, "{why:?}");
            // The five who are there, each once, and the one the item owes most to in front.
            let mut names: Vec<&str> = why.enemies.iter().map(|(name, _)| name.as_str()).collect();
            assert!(
                why.enemies.windows(2).all(|two| two[0].1 >= two[1].1),
                "{why:?}"
            );
            names.sort_unstable();
            let theirs = known
                .enemies
                .iter()
                .filter_map(|seat| seat.champion.as_deref());
            let mut theirs: Vec<&str> = theirs.collect();
            theirs.sort_unstable();
            assert_eq!(names, theirs);
            assert!(
                why.effects.windows(2).all(|two| two[0].1 >= two[1].1),
                "{why:?}"
            );
            // An item with a single effect is its numbers and that effect, and nothing else.
            if let [(_, effect)] = why.effects.as_slice() {
                let fought = why.gain - why.walking;
                assert!((why.stats + effect - fought).abs() < 1e-6, "{why:?}");
            }
            let second = why.second.map(|(id, _)| id);
            assert!(
                second.is_none_or(|id| !answer.order.contains(&id)),
                "{why:?}"
            );
        }
        assert!(told > 0, "{:?}: nothing to tell", answer.order);
        assert_eq!(told, all.len());
    }
}

#[test]
fn what_is_not_in_the_order_has_no_reason() {
    let Some(world) = world() else { return };
    let known = drawn(world, 7);
    let (sheets, table, effort) = (&world.sheets, &world.typical, effort());
    let answer = advise_with(sheets, table, &known, &effort).expect("a sheet");
    let (item, order) = answer.order.split_first().expect("something to buy");
    assert_eq!(why(sheets, table, &known, order, *item, &effort), None);
}
