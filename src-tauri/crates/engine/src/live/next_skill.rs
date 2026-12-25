//! The ability to level next in a running match. The game starts at level 1 with one skill
//! point, so the next skill-up is the one after the points already spent (level 1 at the
//! start), and the order is followed against what the player really levelled.

use std::collections::HashMap;

use serde::Serialize;

use crate::js::{max, or_zero};
use crate::{JsMap, SkillOrder};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct NextSkill {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "string"))]
    pub key: Option<String>,
    pub level: f64,
}

/// `abilities`: the player's ability levels; None when the game does not report them.
pub fn next_skill(skills: &SkillOrder, level: f64, abilities: Option<&JsMap<Option<f64>>>) -> Option<NextSkill> {
    let order = skills.levels.as_ref().filter(|order| !order.is_empty())?;
    let known = abilities.filter(|abilities| !abilities.is_empty());
    let value = |points: &Option<f64>| points.map_or(0.0, or_zero);
    // Without ability levels the points spent follow the level: the current level's is free.
    let spent = match known {
        Some(abilities) => abilities.values().fold(0.0, |s, points| s + value(points)),
        None => max(0.0, level - 1.0),
    };
    if spent >= 18.0 || spent >= order.len() as f64 {
        return None;
    }
    let level = spent + 1.0;
    let Some(abilities) = known else {
        // A number of points that is not whole names no ability.
        let key = (spent.fract() == 0.0 && spent >= 0.0).then(|| order.get(spent as usize).cloned()).flatten();
        return Some(NextSkill { key, level });
    };
    let mut planned: HashMap<&str, f64> = HashMap::new();
    for key in order {
        let points = planned.entry(key).or_insert(0.0);
        *points += 1.0;
        if *points > abilities.get(key).map_or(0.0, value) {
            return Some(NextSkill { key: Some(key.clone()), level });
        }
    }
    None
}
