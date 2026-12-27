//! A recommendation before a match, held while others are picked.

use engine::plan::{usual, ItemQuestion, ItemSeat, Plan};
use engine::screens::Progress;

use crate::common::{id, ids};
use crate::world::{db, db_of_ways, effort, question};

fn further(plan: Plan) -> Plan {
    plan.further(db(), db().book().unwrap(), &effort()).unwrap()
}

/// The whole answer to a question nobody asked before, but for the reasons.
fn worked_out(asked: &ItemQuestion) -> Plan {
    further(further(usual(db(), db().book().unwrap(), asked)))
}

/// The draft before the last enemy was picked.
fn earlier() -> ItemQuestion {
    let mut asked = question();
    asked.enemies.pop();
    asked
}

fn brought(plan: &Plan) -> (Vec<u32>, Vec<u32>, String) {
    (plan.perks.runes.clone(), plan.perks.spells.clone(), plan.skills.order.clone())
}

#[test]
fn the_order_the_others_are_listed_in_is_no_other_question() {
    let mut told = question();
    told.allies.reverse();
    told.enemies.rotate_left(2);
    assert_ne!(told, question());
    assert_eq!(told.ordered(), question().ordered());
}

#[test]
fn the_draft_goes_on_while_others_are_picked_or_one_is_swapped() {
    let (now, before) = (question(), earlier());
    assert!(now.goes_on_from(&before) && now.goes_on_from(&ItemQuestion { me: now.me.clone(), ..ItemQuestion::default() }));
    let seat = |champion: &str| ItemSeat { champion: Some(champion.into()), ..ItemSeat::default() };
    let mut swapped = question();
    swapped.enemies[0] = seat("Teemo");
    assert!(swapped.goes_on_from(&now));
    swapped.allies[0] = seat("Vi");
    assert!(!swapped.goes_on_from(&now), "another draft");
    // My own champion or lane is another question altogether.
    for change in [|me: &mut ItemSeat| me.champion = Some("Darius".into()), |me: &mut ItemSeat| me.role = Some("MIDDLE".into())] {
        let mut mine = question();
        change(&mut mine.me);
        assert!(!mine.goes_on_from(&now));
    }
}

#[test]
fn what_is_on_screen_stays_whole_and_then_changes_all_at_once() {
    let first = worked_out(&earlier());
    let next = first.reopened(&question());
    assert_eq!((next.order.clone(), next.buy.clone(), brought(&next)), (first.order.clone(), first.buy.clone(), brought(&first)));
    assert_eq!(Progress::of(Some(&next)), Progress::Quick);
    // There is never a page of one answer with the items of another.
    let done = further(next);
    assert_eq!(Progress::of(Some(&done)), Progress::Items);
    assert!(done.question.is_about(&question()) && !done.previous.unwrap().reopened);
}

#[test]
fn the_answer_there_was_stays_when_the_new_one_is_about_as_good() {
    // Nobody here does more than attack: one enemy more changes little.
    let first = worked_out(&earlier());
    let next = further(first.reopened(&question()));
    assert_eq!((&next.order, brought(&next)), (&first.order, brought(&first)));
}

#[test]
fn a_clearly_better_answer_takes_the_place_of_the_one_there_was() {
    let db = db();
    let mut first = worked_out(&earlier());
    // As if the fights of before had been for bare health.
    let poor = ids(db, &["Warmog's Armor", "Heartsteel", "Plated Steelcaps"]);
    first.order = poor.clone();
    first.previous.as_mut().unwrap().order = poor;
    let conqueror = std::mem::replace(&mut first.perks.runes[0], 8437);
    let next = further(first.reopened(&question()));
    assert_ne!(next.order[0], id(db, "Warmog's Armor"));
    assert_eq!(next.perks.runes[0], conqueror);
}

#[test]
fn a_match_goes_on_from_its_draft_and_weighs_again_only_if_somebody_is_another() {
    let plan = worked_out(&question().ordered());
    let mut playing = question().ordered();
    (playing.minute, playing.gold) = (0.5, Some(500.0));
    assert!(playing.is_match_of(&plan.question));
    assert!(!plan.taken_into(&playing).previous.unwrap().reopened);
    playing.enemies[0].role = Some("MIDDLE".into());
    assert!(plan.taken_into(&playing).previous.unwrap().reopened, "the lanes were guessed wrong");
    playing.enemies[0].champion = Some("Teemo".into());
    assert!(!playing.is_match_of(&plan.question));
    assert!(!playing.is_match_of(&ItemQuestion { me: playing.me.clone(), ..ItemQuestion::default() }), "nobody was known");
}

#[test]
fn a_draft_is_no_start_for_whoever_brought_a_keystone_nobody_builds_that_with() {
    let plan = worked_out(&question());
    let [with, without] = [plan.perks.runes[0], 8437];
    let db = db_of_ways(&[&[without, plan.order[0]]]);
    let brings = |keystone: u32| {
        let mut playing = question();
        playing.me.runes = Some([&[keystone], &plan.perks.runes[1..]].concat());
        plan.suits(db.book().unwrap(), &playing)
    };
    assert_ne!(with, without);
    assert!(brings(with) && !brings(without));
    assert!(plan.suits(db.book().unwrap(), &question()), "nobody said what was brought");
}
