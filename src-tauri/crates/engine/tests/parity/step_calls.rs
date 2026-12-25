//! The steps behind the answers, compared with their exact numbers.

use engine::builds::{analyze_threats, class_of, item_style, threat_lines};
use engine::counters::{blind_score, matchup};
use engine::live::{apply_enemy_items, enemy_defence, enemy_effects, threat_weights};
use engine::loadout::{skill_order, tune, typical_keystone};
use engine::old_items::{score_items, situational, synergy, Scored};
use engine::{BuildClass, BuildRequest, Db, EnemyItems, EnemyScore, ItemStyle, JsMap, Overrides, Threats};
use gamedata::{Champion, Item};
use serde::{Deserialize, Serialize};

use crate::calls::{give, read, result, Answer};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Args {
    id: Option<String>,
    role: Option<String>,
    cls: Option<BuildClass>,
    style: Option<ItemStyle>,
    champ: Option<String>,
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
    req: Option<BuildRequest>,
    item: Option<u32>,
    #[serde(default)]
    chosen: Vec<u32>,
    me: Option<String>,
    enemy: Option<String>,
    #[serde(default)]
    overrides: Overrides,
}

#[derive(Serialize)]
struct Row<'a> {
    id: u32,
    #[serde(flatten)]
    scored: Scored<'a>,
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
    let item = |id: u32| db.item(id);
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
        "scoreItems" => {
            let req = args.req.as_ref().ok_or_else(|| missing("request"))?;
            let champ = db.champion(&req.champion_id).ok_or_else(|| missing("champion"))?;
            let style = args.style.ok_or_else(|| missing("style"))?;
            let scored = score_items(db, champ, style, &threats, req).map_err(Answer::Refused)?;
            give(&scored.into_iter().map(|scored| Row { id: scored.item.id, scored }).collect::<Vec<_>>())
        }
        "synergy" | "situational" => {
            let style = args.style.ok_or_else(|| missing("style"))?;
            let wanted = args.item.and_then(item).ok_or_else(|| missing("item"))?;
            let chosen: Vec<&Item> = args.chosen.iter().filter_map(|&id| item(id)).collect();
            if name == "synergy" {
                give(&synergy(wanted, &chosen, style))
            } else {
                give(&situational(wanted, style, &threats))
            }
        }
        "teamComposition" => {
            let team: Vec<&Champion> = args.ids.iter().filter_map(|id| db.champion(id)).collect();
            give(&engine::team::team_composition(&team))
        }
        "matchup" => {
            let me = champion(&args.me).ok_or_else(|| missing("me"))?;
            let enemy = champion(&args.enemy).ok_or_else(|| missing("enemy"))?;
            result(matchup(me, enemy, role, Some(&args.overrides)))
        }
        "blindScore" => {
            let me = champion(&args.me).ok_or_else(|| missing("me"))?;
            result(blind_score(me, Some(&args.overrides)))
        }
        "tune" => {
            let cls = args.cls.ok_or_else(|| missing("class"))?;
            give(&tune(cls, role, champion(&args.laner), &threats, champion(&args.champ)))
        }
        "typicalKeystone" => {
            let cls = args.cls.ok_or_else(|| missing("class"))?;
            result(typical_keystone(db, cls, role, champion(&args.champ)))
        }
        _ => {
            let champ = champion(&args.id).ok_or_else(|| missing("champion"))?;
            match (name, args.cls) {
                ("classOf", _) => give(&class_of(champ, role)),
                ("itemStyle", Some(cls)) => give(&item_style(champ, cls, role)),
                ("skillOrder", Some(cls)) => give(&skill_order(champ, cls, role)),
                _ => Err(missing("known function")),
            }
        }
    }
}
