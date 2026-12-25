//! Which target comes first: dying early, combinations, stacking and price.

mod common;

use advisor::{advise, Held, HeldItem, Owned, Scene};
use common::*;
use gamedata::gear::{Effect, Growth, GrowthEvent, ItemSheet, Source};

const DAMAGE: u32 = 1;
const DEFENCE: u32 = 2;

#[test]
fn a_cheap_defence_comes_first_when_i_die_before_using_the_damage() {
    let shelf = catalog(vec![item(DAMAGE, 3000), item(DEFENCE, 1800)]);
    let fight = |dies: bool| {
        By(move |held: &Held, _, _| {
            let damage = 3.0 + if held.has(DAMAGE) { 8.0 } else { 0.0 };
            let lives = match (dies, held.has(DEFENCE)) {
                (false, shielded) => return damage + if shielded { 2.0 } else { 0.0 },
                (true, true) => 1.0,
                (true, false) => 0.25,
            };
            damage * lives
        })
    };
    let asked = request(8.0, 0.0, 1.0);
    let safe = advise(&shelf, &fight(false), &asked, &config());
    let dying = advise(&shelf, &fight(true), &asked, &config());
    assert_eq!(safe.order, [DAMAGE, DEFENCE]);
    assert_eq!(dying.order, [DEFENCE, DAMAGE]);
}

#[test]
fn an_item_only_strong_in_company_is_not_first_but_third() {
    const MULTIPLIER: u32 = 3;
    const PLAIN: u32 = 4;
    let shelf = catalog((1..=4).map(|id| item(id, 3000)).collect());
    let judge = By(|held: &Held, _, _| {
        let flat = |id, worth| if held.has(id) { worth } else { 0.0 };
        let base = 5.0 + flat(1, 10.0) + flat(2, 10.0) + flat(PLAIN, 8.0);
        base * (1.0 + flat(MULTIPLIER, 0.4))
    });
    let advice = advise(&shelf, &judge, &request(8.0, 0.0, 1.0), &config());
    assert_eq!(advice.order[2], MULTIPLIER, "{:?}", advice.order);
}

fn stacking() -> ItemSheet {
    ItemSheet {
        growth: vec![Growth {
            name: "stacks".to_string(),
            max: Some(360.0),
            seconds_to_max: Some(448.0),
            sources: vec![Source {
                event: GrowthEvent::AbilityHit,
                units: 3.0,
            }],
            // Without this the count would change nothing, and nobody would ask about it.
            at_max: vec![Effect::LevelUp { levels: 1 }],
            ..Growth::default()
        }],
        ..item(1, 3000)
    }
}

/// 4 s at once and 13 s more when full, against 9 s at once.
fn grown_judge() -> By<impl Fn(&Held, Scene, f64) -> f64 + Sync> {
    By(|held: &Held, _, _| {
        held.items()
            .iter()
            .map(|&HeldItem { id, units }| match id {
                1 => 4.0 + 13.0 * units / 360.0,
                _ => 9.0,
            })
            .sum::<f64>()
    })
}

#[test]
fn a_stacking_item_bought_too_late_does_not_pay_off() {
    let shelf = catalog(vec![stacking(), item(2, 3000)]);
    let early = advise(&shelf, &grown_judge(), &request(3.0, 0.0, 1.0), &config());
    let late = advise(&shelf, &grown_judge(), &request(34.0, 0.0, 1.0), &config());
    assert_eq!(early.order[0], 1, "{:?}", early.order);
    assert_eq!(late.order[0], 2, "{:?}", late.order);
}

/// Each minute it has other stacks: asking about every one of them left nothing for the rest. Only
/// the paths valued in full tell the stacks apart, and those are most of what a search asks.
#[test]
fn a_stacking_item_in_the_bag_does_not_eat_the_search() {
    let shelf = |owned: ItemSheet| {
        let others = (2..=9).map(|id| item(id, 2600 + 100 * id));
        catalog(others.chain([owned]).collect())
    };
    let mut asked = request(6.0, 0.0, 1.0);
    asked.player.owned = vec![Owned { id: 1, since: 0.0 }];
    let mut endless = stacking();
    endless.growth[0].max = None;
    let grows = advise(&shelf(endless), &grown_judge(), &asked, &config());
    let still = advise(&shelf(item(1, 3000)), &grown_judge(), &asked, &config());
    println!("{} questions against {}", grows.calls, still.calls);
    assert!(
        grows.calls < 3 * still.calls,
        "{} questions against {}",
        grows.calls,
        still.calls
    );
}

#[test]
fn two_of_one_group_never_appear() {
    let shelf = catalog(vec![
        group(item(1, 3000), "same"),
        group(item(2, 3000), "same"),
        item(3, 3000),
        item(4, 3000),
    ]);
    let judge = sum(&[(1, 9.0), (2, 8.9), (3, 2.0), (4, 1.0)]);
    for minute in [3.0, 12.0, 25.0] {
        let order = advise(&shelf, &judge, &request(minute, 0.0, 1.0), &config()).order;
        assert!(!(order.contains(&1) && order.contains(&2)), "{order:?}");
        assert_eq!(order.len(), 3, "{order:?}");
    }
}

#[test]
fn a_dear_item_loses_to_a_cheaper_one_when_the_game_goes_badly() {
    const DEAR: u32 = 1;
    const CHEAP: u32 = 2;
    let shelf = catalog(vec![item(DEAR, 3600), item(CHEAP, 2200)]);
    let judge = sum(&[(DEAR, 21.0), (CHEAP, 8.0)]);
    let rich = advise(&shelf, &judge, &request(8.0, 1500.0, 1.6), &config());
    let poor = advise(&shelf, &judge, &request(20.0, 0.0, 0.5), &config());
    assert_eq!(rich.order[0], DEAR, "{:?}", rich.order);
    assert_eq!(poor.order[0], CHEAP, "{:?}", poor.order);
}
