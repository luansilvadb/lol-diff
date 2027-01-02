//! Why an item, in words: the rules that spoke for it, with who of the five made them speak.

use gamedata::{Champion, DamageType};

use super::choose::Chosen;
use super::question::Match;
use super::rules::RULES;
use super::scene::{has_tag, is_healer, is_shielder, is_tough};
use crate::{Db, ParamValue, TextKey};

/// What a rule has to give an item to be told as a reason for it: about what makes it win over one
/// that a third more people buy.
const LEAST: f64 = 0.3;
const TOLD: usize = 2;
/// Champions a reason names.
const NAMED: usize = 3;

fn who(game: &Match, db: &Db, is: impl Fn(&Champion) -> bool) -> Vec<String> {
    let known = game.enemies.iter().filter_map(|enemy| db.champion(&enemy.champion));
    known.filter(|champion| is(champion)).map(|champion| champion.id.clone()).collect()
}

/// With the champions it is about, when they are few enough to name, and of the team otherwise.
fn about(name: &str, champions: Vec<String>) -> TextKey {
    if champions.is_empty() || champions.len() > NAMED {
        return TextKey::new(format!("why.{name}.team"));
    }
    TextKey::with(format!("why.{name}"), [("champs", ParamValue::Text(champions.join(",")))])
}

fn told(db: &Db, game: &Match, rule: &str) -> TextKey {
    let who = |is: &dyn Fn(&Champion) -> bool| who(game, db, is);
    match rule {
        "armor" => about(rule, who(&|champion| champion.damage_type == DamageType::Ad)),
        "resist" => about(rule, who(&|champion| champion.damage_type == DamageType::Ap)),
        "healers" => about(rule, who(&is_healer)),
        "armored" | "resistant" | "healthy" => about(rule, who(&is_tough)),
        "assassins" => about(rule, who(&|champion| has_tag(champion, "Assassin"))),
        "attackers" => about(rule, who(&|champion| has_tag(champion, "Marksman"))),
        "shielders" => about(rule, who(&is_shielder)),
        _ => TextKey::new(format!("why.{rule}")),
    }
}

/// The strongest first. Without any, the item is what the champion goes for whoever it meets.
pub(super) fn reasons(db: &Db, game: &Match, chosen: &Chosen) -> Vec<TextKey> {
    let mut spoke: Vec<(&str, f64)> = RULES.iter().zip(chosen.rules).map(|(rule, worth)| (rule.name, worth)).collect();
    spoke.retain(|(_, worth)| *worth >= LEAST);
    spoke.sort_by(|a, b| b.1.total_cmp(&a.1));
    let all: Vec<TextKey> = spoke.iter().take(TOLD).map(|(rule, _)| told(db, game, rule)).collect();
    if all.is_empty() { vec![TextKey::new("why.usual")] } else { all }
}
