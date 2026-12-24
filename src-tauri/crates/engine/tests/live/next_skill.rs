//! The next skill-up in a running match.

use engine::live::NextSkill;
use engine::{next_skill, JsMap, SkillOrder};

fn at(level: u32, abilities: Option<[f64; 4]>) -> Option<NextSkill> {
    let order = "Q W E Q Q R Q W Q W R W W E E R E E";
    let levels = Some(order.split(' ').map(String::from).collect());
    let skills = SkillOrder { max: Vec::new(), levels, known: true };
    let abilities: Option<JsMap<Option<f64>>> = abilities.map(|points| {
        ["Q", "W", "E", "R"].iter().zip(points).map(|(key, p)| (key.to_string(), Some(p))).collect()
    });
    next_skill(&skills, f64::from(level), abilities.as_ref())
}

fn take(key: &str, level: u32) -> Option<NextSkill> {
    Some(NextSkill { key: Some(key.to_string()), level: f64::from(level) })
}

#[test]
fn at_the_start_of_the_game_the_first_skill_is_taken_at_level_1() {
    assert_eq!(at(1, Some([0.0; 4])), take("Q", 1));
    assert_eq!(at(1, None), take("Q", 1));
}

#[test]
fn after_spending_the_point_the_next_one_is_for_the_next_level() {
    assert_eq!(at(1, Some([1.0, 0.0, 0.0, 0.0])), take("W", 2));
    assert_eq!(at(6, Some([3.0, 1.0, 1.0, 0.0])), take("R", 6));
}

#[test]
fn the_order_is_followed_against_what_the_player_really_levelled() {
    // Q then E instead of Q then W: W is still missing.
    assert_eq!(at(3, Some([1.0, 0.0, 1.0, 0.0])), take("W", 3));
}

#[test]
fn nothing_left_at_level_18() {
    assert_eq!(at(18, Some([5.0, 5.0, 5.0, 3.0])), None);
}
