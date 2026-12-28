//! Whether those who followed the engine won more, over made-up matches of which the truth is known.

mod common;

use coach::follow::{excesses, loss, Account, Compared, Decision, Kind, Sided, Told};
use common::decided::{decisions, told, World, OTHER, USUAL};

const MATCHES: usize = 8000;

/// One item wins 20 matches more in a hundred, whoever makes it.
const BETTER: World = World {
    worth: 20.0,
    lead: 5.0,
    greedy: 0.0,
};
/// The other item does nothing, and those who are winning anyway make it.
const GREEDY: World = World {
    worth: 0.0,
    lead: 12.0,
    greedy: 10.0,
};

fn account(all: &[Told]) -> Account {
    Sided::new(all, |_| true).account(|_| true)
}

/// Wins in a hundred of those who made the other item over those who did not, nothing held equal.
fn raw(all: &[Decision]) -> f64 {
    let of = |pick: u32| {
        let there: Vec<&Decision> = all.iter().filter(|one| one.pick == pick).collect();
        let won = there.iter().filter(|one| one.won()).count();
        100.0 * won as f64 / there.len() as f64
    };
    of(OTHER) - of(USUAL)
}

#[test]
fn an_item_that_wins_more_is_found() {
    let all = decisions(BETTER, MATCHES, 1);
    let found = account(&told(&all, |_, _| OTHER, 2.0));
    assert!(found.wins.sure(), "{found:?}");
    assert!(
        (found.wins.mean - 20.0).abs() < 1.5 * found.wins.margin,
        "{found:?}"
    );
    assert!(found.wins.margin < 3.0, "{found:?}");
    assert_eq!(found.wins.matches, MATCHES);
    // What one person did says the same.
    assert!(
        found.gold.sure() && found.gold.mean > 0.0 && !found.at_odds(),
        "{found:?}"
    );
}

#[test]
fn an_item_bought_by_whoever_is_winning_is_not_praised() {
    let all = decisions(GREEDY, MATCHES, 2);
    assert!(raw(&all) > 10.0, "{}", raw(&all));
    let found = account(&told(&all, |_, _| OTHER, 2.0));
    assert!(!found.wins.sure(), "{found:?}");
    assert!(found.wins.mean.abs() < 3.0, "{found:?}");
}

#[test]
fn the_other_side_winning_turns_the_sign() {
    let mut all = decisions(BETTER, MATCHES, 3);
    let one = account(&told(&all, |_, _| OTHER, 2.0)).wins;
    all.iter_mut().for_each(|one| one.win = 1 - one.win);
    let other = account(&told(&all, |_, _| OTHER, 2.0)).wins;
    assert!(one.mean > 10.0, "{one:?}");
    assert_eq!((one.mean, one.margin), (-other.mean, other.margin));
    // It is the item that counts and not its name: the two called by each other's change nothing.
    all.iter_mut().for_each(|one| {
        one.win = 1 - one.win;
        one.pick = USUAL + OTHER - one.pick;
    });
    let renamed = account(&told(&all, |_, _| USUAL, -2.0)).wins;
    assert_eq!(renamed, one);
    // Where it is the item of most people that wins, whoever follows the engine loses.
    let worse = World {
        worth: -20.0,
        ..BETTER
    };
    let lost = account(&told(&decisions(worse, MATCHES, 3), |_, _| OTHER, 2.0)).wins;
    assert!(lost.sure() && lost.mean < -15.0, "{lost:?}");
}

#[test]
fn an_engine_that_tells_what_most_people_do_is_worth_nothing() {
    let all = decisions(BETTER, MATCHES, 4);
    let told = told(&all, |_, usual| usual, 0.0);
    assert_eq!(told.len(), MATCHES);
    let found = account(&told);
    assert_eq!((found.wins.mean, found.wins.matches), (0.0, 0));
    assert!(!found.wins.sure() && !found.wins.known);
}

#[test]
fn a_handful_of_matches_says_nothing() {
    let mut all = decisions(BETTER, 400, 5);
    let mut left = 10;
    for one in all.iter_mut().filter(|one| one.pick == OTHER) {
        if left == 0 {
            one.pick = USUAL;
        }
        left = usize::max(left, 1) - 1;
    }
    let found = account(&told(&all, |_, _| OTHER, 2.0));
    assert_eq!(found.wins.matches, 400);
    assert!(!found.wins.known, "{found:?}");
}

#[test]
fn what_is_left_behind_costs_matches_only_where_the_engine_is_right() {
    let all = decisions(BETTER, MATCHES, 6);
    for common in [false, true] {
        let right = loss(&told(&all, |_, _| OTHER, 2.0), common, |_| true);
        // Two seconds left behind are 20 matches in a hundred. How common an item is goes with which
        // of the two it is, so nothing is left to tell once that is held equal too.
        let sure = right.second.sure() && right.second.mean < -7.0;
        assert_eq!(sure, !common, "{right:?}");
    }
    let nothing = decisions(GREEDY, MATCHES, 7);
    let wrong = loss(&told(&nothing, |_, _| OTHER, 2.0), false, |_| true);
    assert!(!wrong.second.sure(), "{wrong:?}");
}

#[test]
fn an_item_of_which_the_engine_says_too_much_is_named() {
    let kinds = |id: u32| {
        vec![if id == OTHER {
            Kind::Spellblade
        } else {
            Kind::Plain
        }]
    };
    let all = decisions(GREEDY, MATCHES, 8);
    // Said to be worth two seconds more, each of ten matches, and it wins none.
    let said = told(&all, |_, _| OTHER, 2.0);
    let found = excesses(Compared::items(&said, &said), 10.0, 200, kinds);
    let [most, least] = [0, 1].map(|at| &found.things[at]);
    assert_eq!((most.id, least.id), (OTHER, USUAL));
    assert!(
        (most.said - 2.0).abs() < 0.01 && (most.over - 20.0).abs() < 3.0,
        "{most:?}"
    );
    let blade = found
        .kinds
        .iter()
        .find(|one| one.kinds == [Kind::Spellblade]);
    assert!(
        blade.is_some_and(|one| (one.over - 20.0).abs() < 3.0),
        "{blade:?}"
    );
    // Where it wins what the engine says, nothing is out of place.
    let all = decisions(BETTER, MATCHES, 9);
    let said = told(&all, |_, _| OTHER, 2.0);
    let right = excesses(Compared::items(&said, &said), 10.0, 200, kinds);
    assert!(
        right.things.iter().all(|one| one.over.abs() < 3.0),
        "{right:?}"
    );
}
