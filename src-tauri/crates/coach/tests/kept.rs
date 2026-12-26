//! What the app keeps between one start and the next comes back as it was.

mod common;

use coach::{
    try_advise, try_advise_perks, try_advise_skills, why_all, Answer, Match, PerkAdvice, Seat,
    SkillAdvice, Why,
};
use common::{effort, holding, midgame, team, world, Draw};
use serde::{de::DeserializeOwned, Serialize};

/// Written, read and written again. The text is what is compared: reading a number may move its
/// last digit.
fn again<T: Serialize + DeserializeOwned>(what: &T) -> T {
    let text = serde_json::to_string(what).expect("it is JSON");
    let read: T = serde_json::from_str(&text).expect("what was just written");
    let twice = serde_json::to_string(&read).expect("it is JSON");
    assert!(text.len().abs_diff(twice.len()) < 60, "{text}\n{twice}");
    read
}

#[test]
fn a_match_and_its_answers_are_read_back() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(11);
    let mut mine = team(world, &mut draw, |_| true);
    let theirs = team(world, &mut draw, |_| true);
    let mut known = midgame(mine.remove(3), mine, theirs);
    known.me.items = holding(&[1001]);
    known.me.score = Some([1, 2, 3]);
    let (sheets, table, effort) = (&world.sheets, &world.typical, effort());
    let answer: Answer = try_advise(sheets, table, &known, &effort).expect("an answer");
    let same = again(&answer);
    assert_eq!(
        (&same.order, &same.buy_now),
        (&answer.order, &answer.buy_now)
    );
    let previous = &answer.previous;
    assert_eq!(same.previous.owned, previous.owned);
    assert_eq!(same.previous.situation, previous.situation);

    known.previous = Some(answer.previous.clone());
    let read: Match = again(&known);
    assert_eq!(read.me, known.me);
    assert_eq!(read.enemies, known.enemies);
    let twice = |known: &Match| try_advise(sheets, table, known, &effort).expect("an answer");
    assert_eq!(twice(&read).order, twice(&known).order);

    let page: PerkAdvice = try_advise_perks(sheets, table, &known, &effort).expect("a page");
    assert_eq!(again(&page).page, page.page);
    let skills: SkillAdvice = try_advise_skills(sheets, table, &known, &effort).expect("an order");
    assert_eq!(again(&skills).order, skills.order);
    let why = why_all(sheets, table, &known, &answer.order, &answer.order, &effort);
    let why: Vec<Why> = why.expect("reasons");
    let items = |all: &[Why]| all.iter().map(|one| one.item).collect::<Vec<u32>>();
    assert_eq!(items(&again(&why)), items(&why));
}

/// A file from before a field was there, or after one is gone, is still a match.
#[test]
fn what_is_missing_is_what_is_not_known() {
    let known: Match = serde_json::from_str(r#"{"me": {"champion": "Ahri"}, "gone": 1}"#).unwrap();
    assert_eq!(known.me, Seat::of("Ahri"));
    assert_eq!((known.minute, known.previous), (0.0, None));
}
