//! The order of the abilities, before a match and while the player ranks them up.

use engine::plan::{usual, ItemQuestion, Plan, Skills};
use engine::screens::{match_screen, Progress};
use engine::Db;

use crate::world::{db, db_of_a_caster, effort, first_item, playing, question, SKILLS};

fn begun(asked: &ItemQuestion) -> Plan {
    usual(db(), db().book().unwrap(), asked)
}

fn bought(ranks: [u8; 4], skills: Skills) -> Skills {
    let mut asked = ItemQuestion { minute: 9.0, gold: Some(600.0), ..question() };
    (asked.me.level, asked.me.ranks) = (Some(ranks.iter().sum()), Some(ranks));
    let plan = Plan { skills, equipped: true, ..begun(&asked) };
    plan.further(db(), db().book().unwrap(), &effort()).unwrap().skills
}

fn counted(order: &str) -> [u8; 4] {
    ['Q', 'W', 'E', 'R'].map(|key| order.chars().filter(|&letter| letter == key).count() as u8)
}

#[test]
fn the_usual_order_says_every_level_and_which_ability_is_finished_first() {
    let request = playing(5.0, 500.0, &[]);
    let shown = match_screen(db(), &request, &begun(&question())).unwrap();
    let skills = shown.build.skills;
    assert_eq!(skills.levels.unwrap().concat(), SKILLS);
    assert_eq!(skills.max, ["Q", "W", "E"]);
    // Three points in Q, one in each of the others: the seventh is the next.
    let next = shown.next_skill.unwrap();
    assert_eq!((next.level, next.key.as_deref()), (7.0, Some("Q")));
}

#[test]
fn an_order_stands_while_the_player_follows_it() {
    let skills = Skills { order: SKILLS.into(), weighed: true };
    // The first six of the order.
    assert_eq!(bought([3, 1, 1, 1], skills.clone()), skills);
}

#[test]
fn whoever_ranked_up_something_else_gets_an_order_from_there() {
    let changed = bought([1, 1, 4, 1], Skills { order: SKILLS.into(), weighed: true });
    assert!(changed.weighed && changed.order != SKILLS);
    assert_eq!(counted(&changed.order[..7]), [1, 1, 4, 1], "{}", changed.order);
    assert_eq!((changed.order.len(), counted(&changed.order)), (18, [5, 5, 5, 3]));
}

#[test]
fn in_a_match_the_runes_are_not_worked_out_and_the_abilities_are() {
    let mut asked = ItemQuestion { minute: 4.0, gold: Some(300.0), ..question() };
    (asked.me.level, asked.me.ranks) = (Some(3), Some([1, 1, 1, 0]));
    let plan = Plan { equipped: true, ..begun(&asked) };
    let perks = plan.perks.clone();
    let next = plan.further(db(), db().book().unwrap(), &effort()).unwrap();
    assert_eq!((next.perks, next.settled, next.skills.weighed), (perks, true, true));
    assert_eq!(Progress::of(Some(&begun(&asked))), Progress::Quick);
}

/// The items are chosen after the abilities, for whoever ranks them up that way.
#[test]
fn what_is_bought_goes_with_the_order_chosen_for_the_match_and_not_with_the_usual_one() {
    const E: u32 = 3;
    let mut asked = ItemQuestion { minute: 9.0, gold: Some(600.0), ..question() };
    // Points that decide nothing yet: only the order chosen says what is finished first.
    (asked.me.level, asked.me.ranks) = (Some(3), Some([1, 1, 1, 0]));
    let bought = |db: &Db| {
        let book = db.book().unwrap();
        let begun = Plan { equipped: true, ..usual(db, book, &asked) };
        begun.further(db, book, &effort()).unwrap()
    };
    // The fights rank E up by the order chosen: by the usual one it stays weak, and so does the
    // ability power that goes into it.
    let plan = bought(&db_of_a_caster(&[]));
    assert_eq!(plan.asked().me.skills.as_ref(), Some(&plan.skills.order));
    assert!(plan.skills.order != SKILLS, "{plan:?}");
    let (first, power) = first_item(&plan.order);
    assert!(power, "{plan:?}");
    // Nobody who finishes E first buys it: the rule goes by the order chosen as well.
    let plan = bought(&db_of_a_caster(&[&[E, first]]));
    assert!(plan.skills.order != SKILLS && !plan.order.contains(&first), "{plan:?}");
}
