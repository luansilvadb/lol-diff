//! What is said of the simulator from fights already fought again, on made-up ones whose answer is
//! known: whether the margin counts when it tells something, and whether the map of errors finds
//! what is wrong. No sheet is needed.

mod common;

use coach::clashes::{apart, calibration, groups, models, places, Bout, Group, Held, Thing};
use coach::Lane;
use common::Draw;

const FIGHTS: u32 = 6000;
/// Fights of one match.
const OF_A_MATCH: u32 = 6;
const PLAIN: [u32; 3] = [1, 2, 3];
const OVERRATED: u32 = 8;
const GOOD: u32 = 9;

fn unit(draw: &mut Draw) -> f64 {
    2.0 * draw.below(10_001) as f64 / 10_000.0 - 1.0
}

/// Duels won by gold and by something else that only a good simulator sees. `sees` is how much of
/// it the margin tells: with 0 it is only noise. Who holds `GOOD` wins more often, and the
/// simulator does not know it; it thinks as much of `OVERRATED`, which does nothing.
fn duels(sees: f64) -> Vec<Bout> {
    let mut draw = Draw::new(11);
    let one = |at: u32| {
        let mut held = || {
            let drawn = draw.below(5);
            let id = PLAIN.iter().chain(&[OVERRATED, GOOD]).nth(drawn);
            Held {
                champion: ["Ann", "Bob", "Cid"][draw.below(3)].to_string(),
                lane: Lane::Middle,
                items: id.copied().into_iter().collect(),
            }
        };
        let people = [vec![held()], vec![held()]];
        let lead = |id: u32| {
            let has = people
                .each_ref()
                .map(|side| f64::from(u8::from(side[0].items.contains(&id))));
            has[0] - has[1]
        };
        let (gold, skill) = (unit(&mut draw), unit(&mut draw));
        let real = gold + skill + 0.8 * lead(GOOD) + 0.7 * unit(&mut draw);
        Bout {
            game: at / OF_A_MATCH,
            tier: ["IRON", "GOLD", "MASTER"][(at / OF_A_MATCH) as usize % 3].to_string(),
            minute: 5.0 + f64::from(at % 30),
            gold: [5000.0 * (1.0 + 0.2 * gold), 5000.0 * (1.0 - 0.2 * gold)],
            levels: [9.0, 9.0],
            margin: 10.0 * (sees * (skill + 0.8 * lead(OVERRATED)) + 0.3 * unit(&mut draw)),
            falls: [0.5; 2],
            fell: if real > 0.0 { [0.0, 1.0] } else { [1.0, 0.0] },
            people,
        }
    };
    (0..FIGHTS).map(one).collect()
}

fn all(bouts: &[Bout]) -> Group {
    groups(bouts, &models(bouts)).remove(0)
}

#[test]
fn a_margin_that_tells_something_adds_to_gold_and_an_empty_one_does_not() {
    let (seeing, blind) = (all(&duels(1.0)), all(&duels(0.0)));
    assert!(seeing.gain.mean > 5.0 * seeing.gain.doubt, "{seeing:?}");
    assert!(seeing.more_right.mean > 0.03, "{seeing:?}");
    assert!(blind.gain.mean < 0.002, "{blind:?}");
    assert!(
        blind.gain.mean > -0.002,
        "it costs next to nothing to ask: {blind:?}"
    );
}

#[test]
fn every_kind_of_fight_is_counted_once() {
    let bouts = duels(1.0);
    let found = groups(&bouts, &models(&bouts));
    let count = |names: &[&str]| -> usize {
        let some = found
            .iter()
            .filter(|one| names.contains(&one.name.as_str()));
        some.map(|one| one.fights).sum()
    };
    assert_eq!(count(&["all"]), bouts.len());
    assert_eq!(count(&["1 x 1"]), bouts.len());
    assert_eq!(
        count(&["before 14", "14 to 25", "25 and later"]),
        bouts.len()
    );
    let tiers = ["iron to silver", "gold to emerald", "diamond and up"];
    assert_eq!(count(&tiers), bouts.len());
}

#[test]
fn a_match_is_judged_by_what_the_others_taught() {
    let bouts = duels(1.0);
    let said = models(&bouts);
    // Whatever becomes of one match, what is said of it stays the same.
    let mut other = bouts.clone();
    let mine = |bout: &Bout| bout.game == 0;
    other
        .iter_mut()
        .filter(|b| mine(b))
        .for_each(|b| b.fell.swap(0, 1));
    let again = models(&other);
    let both = bouts.iter().zip(said.iter().zip(&again));
    for (_, (before, after)) in both.filter(|(bout, _)| mine(bout)) {
        assert_eq!(before, after);
    }
    assert_ne!(said, again, "the others learn from it");
}

#[test]
fn a_side_is_a_side_whichever_is_told_first() {
    let bouts = duels(1.0);
    let turned: Vec<Bout> = bouts
        .iter()
        .map(|bout| {
            let mut bout = bout.clone();
            bout.people.reverse();
            bout.gold.reverse();
            bout.levels.reverse();
            bout.fell.reverse();
            bout.margin = -bout.margin;
            bout
        })
        .collect();
    for (one, other) in models(&bouts).iter().zip(models(&turned)) {
        assert!(
            (one.both + other.both - 1.0).abs() < 1e-6,
            "{one:?} {other:?}"
        );
    }
}

#[test]
fn two_simulators_are_told_apart_on_the_same_fights() {
    let (seeing, blind) = (duels(1.0), duels(0.0));
    let (good, bad) = (models(&seeing), models(&blind));
    let better = apart((&blind, &bad), (&seeing, &good));
    assert!(better.mean > 5.0 * better.doubt, "{better:?}");
    assert_eq!(apart((&blind, &bad), (&blind, &bad)).mean, 0.0);
}

#[test]
fn the_map_finds_what_the_simulator_overrates_and_what_it_misses() {
    let bouts = duels(1.0);
    let found = places(
        &bouts,
        &models(&bouts),
        &|_| vec!["Mage".to_string()],
        50,
        2,
    );
    let first = &found[0];
    let last = &found[found.len() - 1];
    assert_eq!(first.thing, Thing::Item(OVERRATED));
    assert_eq!(last.thing, Thing::Item(GOOD));
    for (place, sign) in [(first, -1.0), (last, 1.0)] {
        for off in [Some(place.off), place.in_lane, place.in_hand] {
            let off = off.expect("drawn often enough");
            assert!(sign * off.mean > 3.0 * off.doubt, "{place:?}");
        }
    }
    let plain = found
        .iter()
        .filter(|one| matches!(one.thing, Thing::Item(id) if PLAIN.contains(&id)));
    let middle = plain.map(|one| one.off.mean.abs()).fold(0.0, f64::max);
    assert!(
        middle < 0.5 * first.off.mean.abs().min(last.off.mean),
        "{found:?}"
    );
    // Everybody is a mage here: it is never on one side only.
    assert!(!found.iter().any(|one| matches!(one.thing, Thing::Class(_))));
}

#[test]
fn an_honest_guess_is_calibrated() {
    let mut draw = Draw::new(5);
    let all: Vec<(u32, f64, bool)> = (0..20_000)
        .map(|at| {
            let said = 0.5 + 0.5 * unit(&mut draw);
            (at, said, 0.5 + 0.5 * unit(&mut draw) < said)
        })
        .collect();
    for bin in calibration(&all) {
        assert!(
            (bin.said - bin.happened.mean).abs() < 2.0 * bin.happened.doubt,
            "{bin:?}"
        );
    }
}
