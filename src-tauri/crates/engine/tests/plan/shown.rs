//! A recommendation on the screens.

use engine::plan::{match_question, usual, MatchMemory, Plan};
use engine::screens::{champion_page, match_screen, MatchAnswer, MatchRequest, Progress};
use engine::Field;
use serde_json::json;

use crate::common::{id, ids, parse};
use crate::world::{db, playing};

fn plan(request: &MatchRequest) -> Plan {
    let db = db();
    let mut memory = MatchMemory::default();
    memory.follow(db, db.book().unwrap(), request);
    usual(db, db.book().unwrap(), &match_question(db, request, &memory))
}

fn shown(request: &MatchRequest, plan: &Plan) -> MatchAnswer {
    match_screen(db(), request, plan).unwrap()
}

#[test]
fn the_page_shows_the_first_three_items_as_the_core_and_the_tied_orders_as_situational() {
    let db = db();
    let asked = parse(json!({ "championId": "Garen", "role": "TOP" }));
    let plan = usual(db, db.book().unwrap(), &engine::plan::lane_question(db, &asked));
    let page = champion_page(db, &asked, Some(&plan)).unwrap();
    assert_eq!(page.setup.items.progress, Progress::Quick);
    let build = page.setup.kit.unwrap().build;
    let of = |list: &[engine::BuildItem]| list.iter().map(|item| item.id).collect::<Vec<_>>();
    assert_eq!(of(&build.core), ids(db, &["Trinity Force", "Black Cleaver", "Sterak's Gage"]));
    assert_eq!(of(&build.later), ids(db, &["Death's Dance", "Eclipse"]));
    assert_eq!(of(&build.situational), ids(db, &["Titanic Hydra"]));
    assert_eq!(build.full.len(), 5, "without the boots");
    assert_eq!((build.order.len(), build.order[1]), (6, build.boots.unwrap().id));
    // Doran's Blade leaves gold for one potion.
    assert_eq!(build.starters.iter().map(|s| (s.id, s.count)).collect::<Vec<_>>(), [(id(db, "Doran's Blade"), 1), (2003, 1)]);
    assert!(build.next.is_absent());
    // Without the sheets the rest of the page is there, and nothing more is on the way.
    let bare = champion_page(db, &asked, None).unwrap().setup;
    assert_eq!(bare.items.progress, Progress::Whole);
    let bare = bare.kit.unwrap().build;
    assert!(bare.order.is_empty() && bare.runes.is_none() && bare.spells.ids.is_empty() && bare.skills.levels.is_none());
}

#[test]
fn in_a_match_what_is_held_comes_first_and_the_next_item_says_its_parts() {
    let db = db();
    let (force, sheen) = (id(db, "Trinity Force"), id(db, "Sheen"));
    let request = playing(12.0, 1000.0, &[id(db, "Black Cleaver"), sheen]);
    let answer = shown(&request, &plan(&request));
    assert_eq!(answer.full_ids[..2], [id(db, "Black Cleaver"), force]);
    assert_eq!(answer.owned, [id(db, "Black Cleaver"), sheen]);
    let Field::Value(next) = answer.build.next else { panic!("nothing next") };
    assert_eq!(next.id, force);
    assert!(next.parts.iter().any(|part| part.id == sheen && part.owned));
    assert!(next.buy.is_some_and(|buy| buy.cost <= 1000.0), "the biggest part the gold covers");
    assert_eq!(answer.items.question.unwrap().minute, 12.0);
}

#[test]
fn the_next_item_is_the_first_of_the_order_whatever_the_gold_buys() {
    let db = db();
    let request = playing(12.0, 1000.0, &[]);
    let (boots, sheen) = (id(db, "Boots"), id(db, "Sheen"));
    let with = |buy: Vec<u32>| {
        let answer = shown(&request, &Plan { buy: Some(buy), settled: true, ..plan(&request) });
        assert_eq!(answer.items.progress, Progress::Items);
        let Field::Value(next) = answer.build.next else { panic!("nothing next") };
        (next.id, next.buy.map(|buy| buy.id))
    };
    let force = id(db, "Trinity Force");
    assert_eq!(with(vec![sheen]), (force, Some(sheen)));
    // Plain boots may be bought on the way.
    assert_eq!(with(vec![boots]), (force, Some(boots)));
    // Nothing is worth it yet: the gold is kept.
    assert_eq!(with(Vec::new()), (force, None));
}

#[test]
fn boots_finished_out_of_sight_are_shown_as_bought() {
    let db = db();
    let steelcaps = id(db, "Plated Steelcaps");
    let mut request = playing(15.0, 300.0, &[]);
    request.me.hidden_boots = Some(parse(json!({ "id": steelcaps, "finished": true })));
    let answer = shown(&request, &plan(&request));
    assert_eq!((answer.full_ids[0], answer.owned), (steelcaps, vec![steelcaps]));
    assert_eq!(answer.build.boots.map(|boots| boots.id), Some(steelcaps));
}
