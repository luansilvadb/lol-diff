//! What is said of a champion, and the table the app reads.

mod common;

use coach::follow::{Brought, Figure, Kind, Report, Told, Verdict, BEFORE, UNTRIED};
use common::decided::{decisions, told, World, OTHER, USUAL};

const BETTER: World = World {
    worth: 25.0,
    lead: 5.0,
    greedy: 0.0,
};

fn figure(mean: f64, margin: f64) -> Figure {
    Figure {
        mean,
        margin,
        matches: 1000,
        known: true,
    }
}

#[test]
fn a_verdict_is_of_the_whole_interval() {
    assert_eq!(Verdict::of(&figure(4.0, 3.9)), Verdict::Passes);
    assert_eq!(Verdict::of(&figure(-4.0, 3.9)), Verdict::Loses);
    assert_eq!(Verdict::of(&figure(1.0, 3.0)), Verdict::Ties);
    assert_eq!(Verdict::of(&figure(3.0, 3.1)), Verdict::Measuring);
    assert_eq!(Verdict::of(&figure(0.0, 100.0)), Verdict::Measuring);
}

#[test]
fn both_the_runes_and_the_items_have_to_hold() {
    use Verdict::{Loses, Measuring, Passes, Ties};
    let table = [
        ((Passes, Passes), Passes),
        ((Ties, Passes), Passes),
        ((Passes, Ties), Passes),
        ((Ties, Ties), Ties),
        ((Passes, Loses), Loses),
        ((Loses, Measuring), Loses),
        ((Passes, Measuring), Measuring),
        ((Measuring, Ties), Measuring),
    ];
    for ((runes, items), both) in table {
        assert_eq!(
            Verdict::both(runes, items, false),
            both,
            "{runes:?} {items:?}"
        );
        assert_eq!(Verdict::both(runes, items, true), Measuring);
    }
}

/// An engine that goes for the item that wins, and for a keystone that does.
fn sides() -> (Vec<Told>, Brought) {
    let items = told(&decisions(BETTER, 6000, 1), |_, _| OTHER, 2.0);
    let mut keystones = told(&decisions(BETTER, 6000, 2), |_, _| OTHER, 2.0);
    keystones.iter_mut().for_each(|one| one.spot.step = BEFORE);
    let brought = Brought {
        keystones,
        ..Brought::default()
    };
    (items, brought)
}

fn report(items: &[Told], brought: &Brought) -> Report {
    let when = ("2026-01-31".to_string(), "16.24".to_string());
    let plain = |_: u32| vec![Kind::Plain];
    Report::new(when, (items, items), brought, (&plain, &plain))
}

#[test]
fn what_nobody_made_never_passes() {
    let (items, brought) = sides();
    let of = |items: &[Told], brought: &Brought| {
        let told = report(items, brought).champions["Champion2"]["middle"].clone();
        (told.verdict, told.untried)
    };
    assert_eq!(of(&items, &brought), (Verdict::Passes, false));
    // The same figures, but hardly anybody ever made that item, or brought that keystone.
    let rare = |all: &[Told]| -> Vec<Told> {
        let one = |one: &Told| Told {
            times: UNTRIED - 1,
            ..one.clone()
        };
        all.iter().map(one).collect()
    };
    assert_eq!(of(&rare(&items), &brought), (Verdict::Measuring, true));
    let unheard = Brought {
        keystones: rare(&brought.keystones),
        ..Brought::default()
    };
    assert_eq!(of(&items, &unheard), (Verdict::Measuring, true));
    // Nor does one of the first three items alone, whatever the others are.
    let mut third = items.clone();
    third.iter_mut().skip(5800).for_each(|one| {
        one.spot.step = 3;
        one.times = 0;
    });
    assert_eq!(of(&third, &brought), (Verdict::Measuring, true));
}

#[test]
fn runes_nobody_asked_about_prove_nothing() {
    let (items, _) = sides();
    let told = report(&items, &Brought::default());
    let one = &told.champions["Champion2"]["middle"];
    assert_eq!((one.verdict, one.untried), (Verdict::Measuring, false));
    let json = serde_json::to_value(one).unwrap();
    assert!(json.get("runes_wins").is_none() && json.get("runes_margin").is_none());
    assert_eq!(told.verdicts["measuring"], 1);
}

#[test]
fn the_table_is_what_the_app_reads() {
    let (items, brought) = sides();
    let table = serde_json::to_value(report(&items, &brought)).unwrap();
    assert_eq!(
        (&table["at"], &table["patch"]),
        (&"2026-01-31".into(), &"16.24".into())
    );
    assert_eq!(table["matches"], 6000);
    let one = &table["champions"]["Champion2"]["middle"];
    assert_eq!(
        (&one["verdict"], &one["untried"]),
        (&"passes".into(), &false.into())
    );
    assert!(one["runes_wins"].is_number() && one["runes_margin"].is_number());
    for of in [&table["total"], &table["tiers"]["high"], one] {
        for figure in ["wins", "margin"] {
            let value = of[figure].as_f64().unwrap();
            assert!(
                (value * 100.0 - (value * 100.0).round()).abs() < 1e-9,
                "{value}"
            );
            assert!(value > 0.0);
        }
    }
    assert_eq!(table["tiers"]["high"]["matches"], 6000);
    // No match can be told from it.
    let text = table.to_string();
    assert!(decisions(BETTER, 50, 1)
        .iter()
        .all(|one| !text.contains(&format!("\"{}\"", one.game))));
}

#[test]
fn both_halves_say_the_same_of_what_is_true() {
    let (items, brought) = sides();
    let told = report(&items, &brought);
    let [open, hidden] = &told.items.halves;
    assert!(open.wins.sure() && hidden.wins.sure());
    assert_eq!(open.wins.matches + hidden.wins.matches, 6000);
    assert_eq!(
        (
            told.items.parted,
            told.items.with_engine + told.items.with_most
        ),
        (6000, 6000)
    );
    assert!(told.items.all.wins.mean > 0.0);
    let taught = &told.champions["Champion2"]["middle"].taught[&1];
    assert_eq!(
        (taught[0].id, taught[0].told, taught[1].id),
        (OTHER, 6000, USUAL)
    );
}
