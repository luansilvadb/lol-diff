//! The functions of the public API.

use engine::{
    champion_record, counter_nudge, infer_roles, is_finished_boots, next_purchase, next_skill, plan_item, Boots, Db, HiddenBoots,
    JsMap, LearningEntry, SkillOrder,
};
use serde::Deserialize;

use crate::calls::{give, read, result, Answer};

type History = Option<Vec<Option<LearningEntry>>>;
type Ids = Option<Vec<Option<f64>>>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Args {
    #[serde(default)]
    id: serde_json::Value,
    #[serde(default)]
    full: Vec<u32>,
    boots: Option<Boots>,
    owned: Ids,
    gold: Option<f64>,
    hidden: Option<HiddenBoots>,
    skills: Option<SkillOrder>,
    level: Option<f64>,
    abilities: Option<JsMap<Option<f64>>>,
    #[serde(default)]
    picks: Vec<engine::roles::RolePick>,
    history: History,
    champion_id: Option<String>,
    enemy_id: Option<String>,
}

pub fn call(db: &Db, name: &str, json: &str) -> Result<Answer, Answer> {
    let args: Args = read(json)?;
    let number = args.id.as_f64();
    let owned: &[Option<f64>] = args.owned.as_deref().unwrap_or_default();
    let history = args.history.as_deref();
    let champion = args.champion_id.as_deref().unwrap_or_default();
    let enemy = args.enemy_id.as_deref();
    match name {
        "nextPurchase" => {
            let (boots, hidden) = (args.boots.as_ref(), args.hidden.as_ref());
            result(next_purchase(db, &args.full, boots, owned, args.gold, hidden))
        }
        "planItem" => result(plan_item(db, number.unwrap_or_default() as u32, owned)),
        "isFinishedBoots" => give(&number.is_some_and(|id| is_finished_boots(db, id))),
        "nextSkill" => {
            let skills = args.skills.as_ref();
            let level = args.level.unwrap_or(f64::NAN);
            give(&skills.and_then(|skills| next_skill(skills, level, args.abilities.as_ref())))
        }
        "inferRoles" => give(&infer_roles(db, &args.picks)),
        "championRecord" => result(champion_record(history, champion, enemy)),
        "counterNudge" => result(counter_nudge(history, champion, enemy)),
        _ => Err(Answer::Unreadable(format!("no function {name}"))),
    }
}
