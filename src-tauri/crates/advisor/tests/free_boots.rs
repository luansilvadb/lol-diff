//! A rune brings the basic boots for nothing at some minute, and the game sells its owner none
//! until then.

mod common;

use advisor::{advise, Advice, Catalog, Opening, Owned, Previous, Request, Timeline};
use common::*;
use gamedata::gear::ItemSheet;

const PAIR: u32 = 3001;
const SWORD: u32 = 10;
const BOW: u32 = 20;
/// When the free pair comes.
const DUE: f64 = 12.0;

fn shelf() -> Catalog {
    let mut sheets: Vec<ItemSheet> = vec![basic_boots(), boots(PAIR)];
    sheets.extend([part(SWORD, 900), part(BOW, 900)]);
    sheets.push(made(1, 3000, &[(SWORD, 900)]));
    sheets.push(made(2, 3000, &[(BOW, 900)]));
    sheets.extend([item(3, 3000), item(4, 3000)]);
    catalog(sheets)
}

fn waiting(minute: f64, gold: f64) -> Request {
    let mut asked = request(minute, gold, 1.0);
    asked.player.free_boots = Some(DUE);
    asked
}

/// Fights in which nothing is worth as much as a pair of boots.
fn ask(asked: &Request) -> Advice {
    let judge = sum(&[
        (BOOTS, 6.0),
        (PAIR, 20.0),
        (1, 9.0),
        (2, 8.0),
        (3, 7.0),
        (4, 6.0),
    ]);
    advise(&shelf(), &judge, asked, &config())
}

fn is_boots(id: &u32) -> bool {
    [BOOTS, PAIR].contains(id)
}

#[test]
fn with_the_rune_no_boots_are_bought_nor_next_before_the_free_pair_comes() {
    for minute in [0.0, 1.5, 5.0, 9.0, 11.9] {
        for gold in [0.0, 300.0, 800.0, 1100.0, 3400.0, 5000.0] {
            let advice = ask(&waiting(minute, gold));
            let (order, buy) = (&advice.order, &advice.shop.buy);
            assert!(!is_boots(&order[0]), "{minute} min, {gold}: {order:?}");
            assert!(!order.contains(&BOOTS), "{minute} min, {gold}: {order:?}");
            assert!(order.contains(&PAIR), "{minute} min, {gold}: {order:?}");
            assert!(!buy.iter().any(is_boots), "{minute} min, {gold}: {buy:?}");
        }
    }
}

#[test]
fn boots_that_come_next_wait_behind_the_item_after_them() {
    let mut asked = waiting(9.0, 400.0);
    asked.player.owned.push(Owned { id: 1, since: 9.0 });
    // As it would be told to somebody without the rune.
    asked.previous = Some(Previous {
        order: vec![1, BOOTS, PAIR, 3, 4],
        buy: vec![BOOTS],
        minute: 8.0,
        ..Previous::default()
    });
    let then = ask(&asked);
    assert!(then.kept);
    assert_eq!(then.order[..2], [3, PAIR], "{:?}", then.order);
    assert!(!then.shop.buy.contains(&BOOTS), "{:?}", then.shop);
}

fn run(asked: &Request, order: &[u32]) -> Timeline {
    let opening = Opening::At(asked.player.minute);
    Timeline::run(&shelf(), &asked.player, order, opening, 40.0)
}

fn ready(run: &Timeline, id: u32) -> f64 {
    let mut done = run.completions().iter();
    done.find(|(other, _)| *other == id)
        .expect("it is completed")
        .1
}

#[test]
fn the_free_boots_count_in_the_recipe_of_the_finished_pair() {
    let catalog = shelf();
    // Nothing else to buy, and just the gold for the rest of the pair.
    let mut asked = waiting(11.0, 800.0);
    asked.player.earned = 1e6;
    let line = run(&asked, &[PAIR]);
    let held = |minute: f64| line.held_at(&catalog, minute);
    assert!(!held(DUE - 0.1).has(BOOTS) && !held(DUE - 0.1).has(PAIR));
    assert!(held(DUE).has(BOOTS), "they come wherever their owner is");
    let mut paid = asked.clone();
    paid.player.free_boots = None;
    paid.player.owned.push(Owned {
        id: BOOTS,
        since: 0.0,
    });
    paid.player.minute = DUE;
    assert_eq!(ask(&paid).shop.buy, [PAIR], "800 are enough with the pair");
    let first_trip = ready(&line, PAIR);
    assert!((DUE..DUE + 4.0).contains(&first_trip), "{first_trip}");
}

#[test]
fn gold_goes_to_the_next_item_while_the_boots_are_not_sold() {
    let asked = waiting(6.0, 900.0);
    let line = run(&asked, &[PAIR, 1, 2]);
    assert!(line.held_at(&shelf(), 6.0).has(SWORD));
    assert!(ready(&line, PAIR) >= DUE);
}

#[test]
fn a_pair_that_comes_sooner_is_finished_sooner() {
    let mut asked = waiting(6.0, 900.0);
    let late = ready(&run(&asked, &[PAIR, 1]), PAIR);
    asked.player.free_boots = Some(8.25);
    let soon = ready(&run(&asked, &[PAIR, 1]), PAIR);
    assert!(soon < late, "{soon} {late}");
}

#[test]
fn without_the_rune_boots_are_bought_as_ever() {
    let asked = request(5.0, 300.0, 1.0);
    assert_eq!(asked.player.free_boots, None);
    let advice = ask(&asked);
    assert!(is_boots(&advice.order[0]), "{:?}", advice.order);
    assert_eq!(advice.shop.buy, [BOOTS]);
    // And neither does it matter to whoever has the pair already.
    let mut shod = asked.clone();
    shod.player.owned.push(Owned {
        id: BOOTS,
        since: 4.0,
    });
    let mut late = shod.clone();
    late.player.free_boots = Some(DUE);
    assert_eq!(ask(&shod), ask(&late));
}
