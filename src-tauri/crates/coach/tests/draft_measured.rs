//! The table of strength made from matches whose truth is known, because the test decided it.

mod common;

use coach::draft::measure::{measure, Made, Played};
use coach::Lane::{Jungle, Top};
use common::drawn::{alike, matches, no_pair, no_team, World};
use common::strengths::damage;
use gamedata::DamageType;

fn made(played: &[Played]) -> Made {
    measure(played, &damage, 1, 4)
}

/// `T0` and `J0` win 6 more in 100 and `T0` has 400 more gold.
fn strong(champion: &str, _: usize) -> [f64; 2] {
    match champion {
        "T0" => [6.0, 400.0],
        "J0" => [6.0, 0.0],
        _ => [0.0, 0.0],
    }
}

#[test]
fn what_each_champion_is_worth_comes_out_of_the_matches() {
    let world = World {
        own: strong,
        pair: no_pair,
        team: no_team,
    };
    let table = made(&matches(&world, 12_000, 5)).table;
    let own = |champion, lane| *table.own(champion, lane).expect("met often");
    // One pick in six is that good: the usual pick of the lane has a sixth of it already.
    let over = |all: f64| all * 5.0 / 6.0;
    let (first, other) = (own("T0", Top), own("T1", Top));
    assert!(
        (first.gold.worth - over(400.0)).abs() < 1.5 * first.gold.margin,
        "{first:?}"
    );
    assert!(
        (first.wins.worth - over(6.0)).abs() < 1.5 * first.wins.margin,
        "{first:?}"
    );
    assert!(first.wins.is_proven() && first.wins.worth > other.wins.worth + 2.0);
    let jungler = own("J0", Jungle);
    assert!(
        jungler.wins.is_proven() && !jungler.gold.is_proven(),
        "{jungler:?}"
    );
    let picks = |lane: usize| table.lanes[lane].champions.values();
    for lane in 0..5 {
        let all: u32 = picks(lane).map(|one| one.matches).sum();
        let mean = |of: fn(&coach::draft::Own) -> f64| {
            picks(lane)
                .map(|one| f64::from(one.matches) * of(one))
                .sum::<f64>()
                / f64::from(all)
        };
        assert_eq!(all, 24_000, "both picks of every match");
        assert!(
            mean(|one| one.gold.worth).abs() < 5.0,
            "nothing is what the usual pick has"
        );
        assert!(mean(|one| one.wins.worth).abs() < 0.2);
    }
}

#[test]
fn a_champion_that_changed_is_told_as_it_is_now() {
    let world = World {
        own: |champion, patch| match champion {
            "T0" if patch <= 3 => [8.0, 0.0],
            _ => [0.0, 0.0],
        },
        pair: no_pair,
        team: no_team,
    };
    let made = made(&matches(&world, 12_000, 6));
    assert!(made.choice.half_life <= 6.0, "{:?}", made.choice);
    let now = made.table.own("T0", Top).expect("met often").wins;
    assert!(
        now.worth < 4.0 - 0.5,
        "{now:?}: less than the mean of all the patches"
    );
}

/// Gold that is there only when `T1` meets `T2`.
fn meet(one: &str, other: &str) -> f64 {
    match (one, other) {
        ("T1", "T2") => 900.0,
        _ => 0.0,
    }
}

#[test]
fn who_faces_whom_is_kept_only_where_hidden_matches_bear_it_out() {
    let world = World {
        own: alike,
        pair: meet,
        team: no_team,
    };
    let made = made(&matches(&world, 12_000, 7));
    let [top, others @ ..] = &made.table.lanes;
    let pairs = top.pairs.as_ref().expect("the top lane keeps them");
    let gold = pairs.between("T1", "T2").expect("they met").gold;
    assert!(gold.is_proven() && gold.worth > 300.0, "{gold:?}");
    assert_eq!(
        pairs.between("T2", "T1").expect("they met").gold.worth,
        -gold.worth
    );
    assert!(
        pairs.wins(100.0).is_some_and(|wins| wins > 0.5),
        "{:?}",
        pairs.worth
    );
    let kept = others.iter().filter(|lane| lane.pairs.is_some()).count();
    assert_eq!(kept, 0, "nothing was there to be found in the other lanes");
    let counters = made.proof.counters;
    assert!((counters.said - counters.happened.worth).abs() < 2.0 * counters.happened.margin);
}

/// Everybody whose number is 3 or more deals magic damage.
fn by_number(champion: &str) -> Option<DamageType> {
    let number = champion.chars().last()?.to_digit(10)?;
    Some(if number < 3 {
        DamageType::Ad
    } else {
        DamageType::Ap
    })
}

#[test]
fn a_team_with_one_type_of_damage_is_found_out() {
    let physical = |team: &[String; 5]| {
        let mut four = team.iter().take(4).map(|one| by_number(one));
        let all = four.all(|one| one == Some(DamageType::Ad));
        if all {
            -12.0
        } else {
            0.0
        }
    };
    let world = World {
        own: alike,
        pair: no_pair,
        team: physical,
    };
    let table = measure(&matches(&world, 16_000, 8), &by_number, 1, 4).table;
    let cost = table.one_type(DamageType::Ad).expect("proven");
    let margin = table.physical.wins.margin;
    assert!((cost + 12.0).abs() < 1.5 * margin, "{cost} ±{margin}");
    let magic = table.magic.wins;
    assert!(magic.worth.abs() < 1.5 * magic.margin, "{magic:?}");
    let share = f64::from(table.physical.matches) / 32_000.0;
    assert!((share - 1.0 / 16.0).abs() < 0.01, "{share}");
}
