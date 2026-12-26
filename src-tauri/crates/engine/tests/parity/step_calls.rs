//! The steps behind the answers, compared with their exact numbers.

use engine::builds::{analyze_threats, class_of, item_style, threat_lines};
use engine::live::{apply_enemy_items, enemy_defence, enemy_effects, threat_weights};
use engine::{BuildClass, BuildRequest, Db, EnemyItems, EnemyScore, JsMap, Threats};
use gamedata::Champion;
use serde::Deserialize;

use crate::calls::{give, read, result, Answer};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Args {
    id: Option<String>,
    role: Option<String>,
    cls: Option<BuildClass>,
    laner: Option<String>,
    #[serde(default)]
    enemies: Vec<String>,
    #[serde(default)]
    ids: Vec<String>,
    #[serde(default)]
    weights: JsMap<f64>,
    threats: Option<Threats>,
    enemy_items: Option<EnemyItems>,
    enemy_stats: Option<JsMap<Option<EnemyScore>>>,
}

pub fn call(db: &Db, name: &str, json: &str) -> Result<Answer, Answer> {
    if name == "enemyDefence" {
        let req: BuildRequest = read(json)?;
        return give(&enemy_defence(db, &req));
    }
    let args: Args = read(json)?;
    let missing = |what: &str| Answer::Unreadable(format!("no {what}"));
    let champion = |id: &Option<String>| id.as_deref().and_then(|id| db.champion(id));
    let role = args.role.as_deref();
    let threats = args.threats.clone().unwrap_or_default();
    let items = args.enemy_items.as_ref();
    match name {
        "analyzeThreats" => {
            let enemies: Vec<&Champion> = args.enemies.iter().filter_map(|id| db.champion(id)).collect();
            let weight = |e: &Champion| args.weights.get(&e.id).copied().filter(|&w| w != 0.0).unwrap_or(1.0);
            give(&analyze_threats(champion(&args.laner), &enemies, weight))
        }
        "threatLines" => give(&threat_lines(&threats, &args.weights)),
        "applyEnemyItems" => result(apply_enemy_items(db, threats, items, &args.weights)),
        "enemyEffects" => give(&enemy_effects(db, items, &args.weights)),
        "threatWeights" => give(&threat_weights(db, args.enemy_stats.as_ref(), items)),
        "teamComposition" => {
            let team: Vec<&Champion> = args.ids.iter().filter_map(|id| db.champion(id)).collect();
            give(&engine::team::team_composition(&team))
        }
        _ => {
            let champ = champion(&args.id).ok_or_else(|| missing("champion"))?;
            match (name, args.cls) {
                ("classOf", _) => give(&class_of(champ, role)),
                ("itemStyle", Some(cls)) => give(&item_style(champ, cls, role)),
                _ => Err(missing("known function")),
            }
        }
    }
}
