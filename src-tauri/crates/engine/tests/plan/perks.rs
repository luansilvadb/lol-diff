//! What to bring into the match: the usual page at once, and the one the fights choose.

use engine::plan::{lane_question, usual, ItemQuestion, Perks, Plan};
use engine::screens::{champion_page, Progress};
use serde_json::json;

use crate::common::parse;
use crate::world::{db, effort, question, PAGE, SHARDS, SPELLS};

const CONQUEROR: u32 = 8010;
const SMITE: u32 = 11;

fn begun(asked: &ItemQuestion) -> Plan {
    usual(db(), db().book().unwrap(), asked)
}

fn further(plan: Plan) -> Plan {
    plan.further(db(), db().book().unwrap(), &effort()).unwrap()
}

#[test]
fn the_usual_page_is_there_at_once_with_its_trees_and_spells() {
    let asked = parse(json!({ "championId": "Garen", "role": "TOP", "overrides": {} }));
    let page = champion_page(db(), &asked, Some(&begun(&lane_question(db(), &asked)))).unwrap().setup;
    assert_eq!(page.items.progress, Progress::Quick);
    let build = page.kit.unwrap().build;
    let runes = build.runes.unwrap();
    assert_eq!((runes.primary_style_id, runes.sub_style_id), (8400, 8000));
    assert_eq!(runes.selected_perk_ids, [&PAGE[..], &SHARDS[..]].concat());
    assert_eq!((runes.reasons, build.spells.ids), (vec!["loadout.usual".to_string()], SPELLS.to_vec()));
}

#[test]
fn the_page_comes_first_and_the_items_are_bought_with_it() {
    let brought = further(begun(&question()));
    assert_eq!(Progress::of(Some(&brought)), Progress::Runes);
    assert_eq!(brought.perks.runes[0], CONQUEROR, "the only one worth much here");
    assert!(brought.perks.reason.is_some_and(|key| key.starts_with("loadout.why.")));
    assert!(brought.skills.weighed && brought.buy.is_none());
    let bought = further(brought.clone());
    assert_eq!((Progress::of(Some(&bought)), &bought.perks), (Progress::Items, &brought.perks));
    // What was asked is told as it was asked.
    assert_eq!((bought.question, bought.skills), (question(), brought.skills));
}

#[test]
fn a_page_that_differs_in_a_detail_does_not_take_the_place_of_the_one_there_was() {
    let found = further(begun(&question())).perks;
    let held = |change: &dyn Fn(&mut Perks)| {
        let mut perks = found.clone();
        change(&mut perks);
        let earlier = Plan { perks: perks.clone(), ..Plan::default() };
        (further(begun(&question()).after(Some(&earlier))).perks, perks)
    };
    let (kept, shard) = held(&|perks| perks.shards[0] = if perks.shards[0] == 5005 { 5007 } else { 5005 });
    assert_eq!(kept.shards, shard.shards);
    // Other spells are never a detail.
    let (changed, spells) = held(&|perks| perks.spells = vec![4, 6]);
    assert!(found.spells != spells.spells && changed.spells == found.spells);
}

#[test]
fn smite_is_the_jungles_only() {
    let mut asked = question();
    let spells = |asked: &ItemQuestion| begun(asked).perks.spells;
    // Nobody plays Garen there: the page is that of the lane he has, but the spells are not.
    asked.me.role = Some("JUNGLE".into());
    assert_eq!(spells(&asked), [4, SMITE]);
    asked.me.champion = Some("XinZhao".into());
    assert_eq!(spells(&asked), [4, SMITE]);
    asked.me.role = Some("TOP".into());
    assert_eq!(spells(&asked), SPELLS);
}

#[test]
fn a_champion_nobody_describes_has_no_page_and_nothing_to_wait_for() {
    let mut asked = question();
    asked.me.champion = Some("Nobody".into());
    let plan = further(further(begun(&asked)));
    assert_eq!((plan.perks.clone(), Progress::of(Some(&plan))), (Perks::default(), Progress::Whole));
}
