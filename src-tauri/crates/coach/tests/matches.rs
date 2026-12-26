//! The judge from outside, over made-up figures of which the truth is known.

mod common;

use coach::matches::{foretell, later, levelled, regress, Bag, Equal, Pieces, Row};
use common::bags::{bag, chance};
use common::{Draw, LANES};

/// Ten bags of each of `games` matches, in twenty groups.
fn rows<const N: usize>(
    games: u32,
    seed: u64,
    one: impl Fn(&mut Draw) -> ([f64; N], f64),
) -> Vec<Row<N>> {
    let mut draw = Draw::new(seed);
    let mut all = Vec::new();
    for game in 0..games {
        for group in 0..10 {
            let (figures, won) = one(&mut draw);
            // Champions win more or less often than others, whatever they hold.
            let (group, usual) = (group + 10 * (game % 2), 7.0 * f64::from(group));
            all.push(Row {
                game,
                group,
                figures,
                won: won + usual,
            });
        }
    }
    all
}

fn none<const N: usize>(rows: &[Row<N>]) -> Vec<[f64; 1]> {
    vec![[0.0]; rows.len()]
}

#[test]
fn what_each_figure_wins_is_found_again() {
    let rows = rows(400, 1, |draw| {
        let figures = [chance(draw), chance(draw), 0.0];
        (
            figures,
            3.0 * figures[0] - 1.5 * figures[1] + 20.0 * chance(draw),
        )
    });
    let [one, other, nothing] = regress(&levelled(&rows, &none(&rows)));
    assert!((one.mean - 3.0).abs() < one.doubt, "{one:?}");
    assert!((other.mean + 1.5).abs() < other.doubt, "{other:?}");
    assert!(one.doubt < 1.0, "{one:?}");
    // A figure that is always the same says nothing, and does not take from the others.
    assert_eq!((nothing.mean, nothing.doubt), (0.0, 0.0));
}

#[test]
fn what_comes_with_a_figure_is_not_taken_for_it() {
    // Who is ahead wins, and buys more of the first figure, which does nothing.
    let mut leads = Vec::new();
    let mut all = rows(400, 2, |draw| {
        let lead = chance(draw);
        (
            [lead + 0.5 * chance(draw)],
            10.0 * lead + 5.0 * chance(draw),
        )
    });
    // The same numbers drawn again, for the lead alone.
    rows(400, 2, |draw| {
        let lead = chance(draw);
        chance(draw);
        chance(draw);
        ([lead], 0.0)
    })
    .iter()
    .for_each(|row| leads.push(row.figures));
    let [fooled] = regress(&levelled(&all, &none(&all)));
    assert!(fooled.mean > 5.0, "{fooled:?}");
    all = levelled(&all, &leads);
    let [right] = regress(&all);
    assert!(right.mean.abs() < right.doubt, "{right:?}");
}

#[test]
fn ten_of_the_same_match_are_not_ten_proofs() {
    let apart = rows(300, 3, |draw| ([chance(draw)], 20.0 * chance(draw)));
    let mut copied = Vec::new();
    for row in &apart {
        copied.extend([*row; 5]);
    }
    let [one] = regress(&levelled(&apart, &none(&apart)));
    let [five] = regress(&levelled(&copied, &none(&copied)));
    assert!((one.mean - five.mean).abs() < 1e-6);
    assert!((one.doubt - five.doubt).abs() < 1e-6, "{one:?} {five:?}");
}

#[test]
fn a_value_that_knows_foretells_and_noise_does_not() {
    let make = |seed| {
        let rows = rows(600, seed, |draw| {
            let truth = chance(draw);
            ([chance(draw), truth], 10.0 * truth + 20.0 * chance(draw))
        });
        levelled(&rows, &none(&rows))
    };
    let told = foretell(&make(4), &make(5));
    assert!(told.said.mean < told.said.doubt, "{told:?}");
    assert!(told.counted.mean > told.counted.doubt, "{told:?}");
    assert!((told.more.mean - (told.counted.mean - told.said.mean)).abs() < 1e-6);
}

/// Whoever was being killed at 14 bought defense, which did nothing, and lost to the killing.
#[test]
fn defense_is_not_blamed_for_the_killing_it_was_bought_against() {
    let mut draw = Draw::new(6);
    let mut all = Vec::new();
    for game in 0..600 {
        for at in 0..10 {
            let won = at < 5;
            let killed = chance(&mut draw) + if won { -0.4 } else { 0.4 };
            let bought = 5.0 * killed + chance(&mut draw);
            for (minute, defense) in [(14.0, 0.0), (20.0, bought)] {
                let mut bag = bag(game, minute, won);
                bag.lane = LANES[at % 5].0;
                bag.value = Pieces {
                    team: defense,
                    defense,
                    ..Pieces::default()
                };
                bag.rest = [0.0, 10.0 * killed, 0.0, 0.0];
                all.push(bag);
            }
        }
    }
    let at_20: Vec<Bag> = all
        .iter()
        .filter(|bag| bag.minute == 20.0)
        .cloned()
        .collect();
    let blamed = {
        let rows: Vec<Row<1>> = at_20
            .iter()
            .map(|bag| Row {
                game: bag.game,
                group: 0,
                figures: [bag.value.defense],
                won: if bag.won { 100.0 } else { 0.0 },
            })
            .collect();
        regress(&levelled(&rows, &none(&rows)))[0]
    };
    assert!(blamed.mean < -2.0 * blamed.doubt, "{blamed:?}");
    let all: Vec<&Bag> = all.iter().collect();
    for equal in Equal::ALL {
        let [defense, ..] = later(&all, (14.0, 20.0), equal).parts;
        assert!(defense.count == at_20.len(), "{defense:?}");
        assert!(
            defense.mean.abs() < 1.3 * defense.doubt,
            "{equal:?}: {defense:?}"
        );
    }
}
