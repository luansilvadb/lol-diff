//! The buy order with what is bought and the parts of each item.

use engine::screens::{buy_steps, BuyStep, StepState};
use engine::Field;
use serde_json::json;

use crate::common::{db, parse};
use crate::model::{ids, me, model};

fn step(steps: Vec<BuyStep>, id: u32) -> BuyStep {
    steps.into_iter().find(|step| step.id == id).expect("the step")
}

#[test]
fn each_step_is_owned_next_or_later() {
    let db = db();
    let ids = ids(&db);
    let steps = buy_steps(&db, &me(0.0, &[ids.luden]), &model(&db, &[ids.luden], Some(ids.zhonya))).unwrap();
    let states: Vec<StepState> = steps.iter().map(|step| step.state).collect();
    assert_eq!(states, [StepState::Owned, StepState::Later, StepState::Next, StepState::Later]);
    assert!(steps[0].parts.is_empty());
}

#[test]
fn a_pending_item_lists_its_parts_ticking_the_ones_held() {
    let db = db();
    let ids = ids(&db);
    let rod = db.item(ids.zhonya).unwrap().from[0];
    let zhonya = step(buy_steps(&db, &me(0.0, &[rod]), &model(&db, &[], Some(ids.zhonya))).unwrap(), ids.zhonya);
    assert!(zhonya.parts.iter().any(|part| part.id == rod && part.owned));
    assert!(zhonya.parts.len() > 1);
}

#[test]
fn boots_the_game_does_not_list_count_as_a_part_of_the_boots_to_buy() {
    let db = db();
    let ids = ids(&db);
    let plain = db.item(ids.boots).unwrap().from[0];
    let mut player = me(0.0, &[]);
    player.hidden_boots = Some(parse(json!({ "id": plain, "finished": false })));
    assert!(matches!(&player.hidden_boots, Some(hidden) if hidden.finished == Field::Value(false)));
    let boots = step(buy_steps(&db, &player, &model(&db, &[], Some(ids.zhonya))).unwrap(), ids.boots);
    assert!(boots.parts.iter().any(|part| part.id == plain && part.owned));
}

#[test]
fn boots_that_are_not_sold_yet_wait_in_their_place_whatever_the_gold() {
    let db = db();
    let mut waiting = model(&db, &[], Some(ids(&db).luden));
    waiting.boots_wait = true;
    let steps = buy_steps(&db, &me(5000.0, &[]), &waiting).unwrap();
    let states: Vec<StepState> = steps.iter().map(|step| step.state).collect();
    assert_eq!(states, [StepState::Next, StepState::Waiting, StepState::Later, StepState::Later]);
}
