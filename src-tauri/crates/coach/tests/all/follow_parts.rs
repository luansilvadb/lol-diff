//! What `coach follow` says of items and runes apart, what it leaves unsaid, how long it goes on
//! asking, and what one champion measured again leaves in place.

use coach::follow::{
    excesses, merged, worth_asking, Brought, Compared, Kind, Report, Told, BEFORE,
};
use coach::progress::summed;
use gamedata::{ProgressReading, Verdict};
use serde_json::{json, Value};

use crate::common::decided::{decisions, told, World, OTHER};

const BETTER: World = World {
    worth: 25.0,
    lead: 5.0,
    greedy: 0.0,
};

fn report(items: &[Told], mut keystones: Vec<Told>) -> Value {
    keystones.iter_mut().for_each(|one| one.spot.step = BEFORE);
    let brought = Brought {
        keystones,
        ..Brought::default()
    };
    let when = ("2026-01-31".to_string(), "16.24".to_string());
    let plain = |_: u32| vec![Kind::Plain];
    let report = Report::new(when, (items, items), &brought, (&plain, &plain));
    serde_json::to_value(report).expect("a report is JSON")
}

fn better(count: usize) -> Vec<Told> {
    told(&decisions(BETTER, count, 1), |_, _| OTHER, 2.0)
}

#[test]
fn items_are_answered_while_the_runes_are_not() {
    let table = report(&better(6000), Vec::new());
    let one = &table["champions"]["Champion2"]["middle"];
    assert_eq!(one["items_verdict"], "passes");
    assert_eq!(one["runes_verdict"], "measuring");
    assert_eq!(one["verdict"], "measuring");
    assert!(one["wins"].as_f64().is_some_and(|wins| wins > 0.0));
    // Not measured is not a zero.
    assert!(one.get("runes_wins").is_none() && one.get("runes_margin").is_none());
    let runes = &one["runes"]["wins"];
    assert!(runes.get("mean").is_none() && runes.get("margin").is_none());
    assert_eq!(runes["known"], false);
}

#[test]
fn a_side_short_of_thirty_has_no_figure() {
    let table = report(&better(40), Vec::new());
    let one = &table["champions"]["Champion2"]["middle"];
    assert!(
        one.get("wins").is_none() && one.get("margin").is_none(),
        "{one}"
    );
}

#[test]
fn the_app_takes_a_champion_that_loses_by_its_runes_alone() {
    // The engine goes for what most people buy, so its items say nothing; its keystone loses.
    let same = told(&decisions(BETTER, 6000, 1), |_, usual| usual, 0.0);
    let worse = World {
        worth: -25.0,
        ..BETTER
    };
    let keystones = told(&decisions(worse, 6000, 2), |_, _| OTHER, 2.0);
    let table = report(&same, keystones);
    let one = &table["champions"]["Champion2"]["middle"];
    assert_eq!((&one["verdict"], one.get("wins")), (&json!("loses"), None));
    let reading: ProgressReading = serde_json::from_value(table).expect("progress reads it");
    let kept = summed(reading).expect("it is sound");
    assert_eq!(
        kept.champions["Champion2"]["middle"].verdict,
        Verdict::Loses
    );
}

#[test]
fn plain_numbers_have_their_own_line_among_the_kinds() {
    let kinds = |id: u32| {
        vec![if id == OTHER {
            Kind::Plain
        } else {
            Kind::Active
        }]
    };
    // Whoever is winning makes it and it wins nothing, while the engine says two seconds more.
    let greedy = World {
        worth: 0.0,
        lead: 12.0,
        greedy: 10.0,
    };
    let all = told(&decisions(greedy, 8000, 8), |_, _| OTHER, 2.0);
    let found = excesses(Compared::items(&all, &all), 10.0, 200, kinds);
    let plain = found.kinds.iter().find(|one| one.kinds == [Kind::Plain]);
    let plain = plain.expect("there is a line for them");
    assert!((plain.said - 2.0).abs() < 0.01, "{plain:?}");
    assert!((plain.over - 20.0).abs() < 3.0, "{plain:?}");
}

#[test]
fn what_was_never_valued_is_not_said_to_be_worth_nothing() {
    let mut all = better(2000);
    all.iter_mut()
        .for_each(|one| one.worth.retain(|(id, _)| *id != OTHER));
    let found = excesses(Compared::items(&all, &all), 10.0, 200, |_| {
        vec![Kind::Plain]
    });
    assert!(found.things.iter().all(|one| one.id != OTHER), "{found:?}");
}

#[test]
fn matches_are_asked_about_until_there_are_none_left_or_a_side_will_never_do() {
    let more = |sides: &[[usize; 2]], asked| worth_asking(sides.iter().copied(), asked, 6000);
    assert!(more(&[[0, 0]], 0));
    // Short of 30 on one side, at a rate that gets there.
    assert!(more(&[[90, 10]], 150));
    // Thirty on each side give a figure, not a verdict: the rest of the matches narrow it.
    assert!(more(&[[30, 30], [45, 31]], 600));
    // One lane that can still get there is enough to go on.
    assert!(more(&[[900, 0], [12, 40]], 600));
    // Nobody on one side: the engine says what most people do.
    assert!(!more(&[[0, 0]], 150));
    // At this rate all the matches there are would not make half of 30.
    assert!(!more(&[[90, 1]], 600));
    assert!(!more(&[[90, 10]], 6000));
}

#[test]
fn a_champion_measured_again_does_not_take_the_others_away() {
    let lane = |verdict: &str, asked: usize| json!({ "verdict": verdict, "unproven": [{ "asked": asked }] });
    let before = json!({
        "at": "2026-01-01", "total": { "wins": 1.0, "margin": 0.5 },
        "champions": {
            "Annie": { "middle": lane("passes", 900) },
            "Olaf": { "top": lane("ties", 500), "jungle": lane("loses", 800) },
        },
    });
    let after = json!({ "at": "2026-02-01", "champions": { "Annie": { "middle": lane("loses", 900) } },
            "agreement": { "pages": 31 } });
    let all = merged(before, after).expect("both have champions");
    assert_eq!(all["champions"]["Olaf"]["top"]["verdict"], "ties");
    assert_eq!(all["champions"]["Annie"]["middle"]["verdict"], "loses");
    assert_eq!(all["at"], "2026-01-01");
    assert_eq!(all["total"]["wins"], 1.0);
    assert_eq!(all["agreement"]["pages"], 31);
    // Olaf is judged by the lane asked about most.
    let verdicts = json!({ "passes": 0, "ties": 0, "loses": 2, "measuring": 0 });
    assert_eq!(all["verdicts"], verdicts);
    // What has nothing to keep is not written over.
    assert!(merged(json!({ "at": "x" }), json!({ "champions": {} })).is_err());
}
