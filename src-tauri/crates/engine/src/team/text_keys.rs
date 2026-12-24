//! Every translation key the team rules can answer with, to check the language files hold them.

use super::briefs::TRAITS;
use super::composition::{plan_lines, MIXED, STYLES, WARNINGS};
use super::predicates::CLASS_ORDER;
use super::ALLY_RULES;
use crate::knowledge::BRIEFS;

pub fn text_keys() -> Vec<String> {
    let classes = CLASS_ORDER.iter().chain(&["OTHER"]).map(|class| format!("brief.class.{class}"));
    let styles = STYLES.iter().map(|(style, _)| *style).chain([MIXED]);
    let plans = styles.flat_map(|style| (1..=plan_lines(style)).map(move |line| format!("comp.plan.{style}.{line}")));
    let listed = TRAITS.iter().map(|(key, _)| *key).chain(ALLY_RULES.iter().map(|(key, _)| *key));
    let fixed = listed.chain(BRIEFS.iter().map(|(_, key)| *key)).chain(WARNINGS.iter().map(|(key, _)| *key));
    classes.chain(plans).chain(fixed.map(String::from)).collect()
}
