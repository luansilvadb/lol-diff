//! The ally tip the loading screen shows first.

use engine::screens::headline_tip;
use engine::team::AllyTip;
use engine::{TextKey, ALLY_RULES};

fn ally(keys: &[&str]) -> AllyTip {
    let tips = keys.iter().map(|key| TextKey::new(key.to_string())).collect();
    AllyTip { champion_id: "X".to_string(), role: None, tips }
}

#[test]
fn the_tip_to_show_first_is_the_highest_ranked_rule_among_all_allies() {
    let (top, next) = (ALLY_RULES[0].0, ALLY_RULES[1].0);
    let tip = headline_tip(&[ally(&[next]), ally(&[top])]);
    assert_eq!(tip.map(|tip| tip.key), Some(top.to_string()));
    assert!(headline_tip(&[ally(&[])]).is_none());
}
