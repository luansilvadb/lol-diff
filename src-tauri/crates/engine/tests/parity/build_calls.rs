//! The functions of the public API.

use engine::loadout::ClientPage;
use engine::old_items::{item_lessons, recommend_build};
use engine::team::Pick;
use engine::{
    ally_tips, champion_brief, champion_matchups, champion_record, closest_page, counter_nudge, infer_roles,
    is_finished_boots, next_purchase, next_skill, plan_item, rune_guide,
    suggest_counters, team_notes, Boots, Db, HiddenBoots, JsMap, LearningEntry, Overrides, RunePage, SkillOrder,
};
use serde::Deserialize;

use crate::calls::{give, read, request, result, Answer};

type History = Option<Vec<Option<LearningEntry>>>;
type Ids = Option<Vec<Option<f64>>>;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Args {
    #[serde(default)]
    id: serde_json::Value,
    #[serde(default)]
    overrides: Overrides,
    #[serde(default)]
    pages: Vec<ClientPage>,
    ours: Option<RunePage>,
    #[serde(default)]
    full: Vec<u32>,
    boots: Option<Boots>,
    owned: Ids,
    gold: Option<f64>,
    hidden: Option<HiddenBoots>,
    skills: Option<SkillOrder>,
    level: Option<f64>,
    abilities: Option<JsMap<Option<f64>>>,
    me: Option<Pick>,
    #[serde(default)]
    allies: Vec<Pick>,
    #[serde(default)]
    picks: Vec<engine::roles::RolePick>,
    history: History,
    champion_id: Option<String>,
    enemy_id: Option<String>,
    #[serde(default)]
    enemy_ids: Vec<Option<String>>,
}

fn learning(name: &str, args: &Args) -> Result<Answer, Answer> {
    let history = args.history.as_deref();
    let champion = args.champion_id.as_deref().unwrap_or_default();
    let enemy = args.enemy_id.as_deref();
    match name {
        "championRecord" => result(champion_record(history, champion, enemy)),
        "counterNudge" => result(counter_nudge(history, champion, enemy)),
        _ => {
            let enemy_id = enemy.filter(|id| !id.is_empty());
            let context = engine::old_items::Context { enemy_id, enemy_ids: &args.enemy_ids };
            result(item_lessons(history, champion, &context))
        }
    }
}

// What a build has gained since the answers were recorded, and the old engine leaves empty.
fn as_recorded(answer: Answer) -> Answer {
    let Answer::Given { json, request } = answer else { return answer };
    let json = json.replace(r#""later":[],"#, "").replace(r#","reasons":[]},"core""#, r#"},"core""#);
    Answer::Given { json, request }
}

pub fn call(db: &Db, name: &str, json: &str) -> Result<Answer, Answer> {
    match name {
        "recommendBuild" => return request(json, |req| recommend_build(db, req)).map(as_recorded),
        "suggestCounters" => return request(json, |req| suggest_counters(db, req)),
        "runeGuide" => return request(json, |query| rune_guide(db, query)),
        "teamNotes" => return request(json, |query| team_notes(db, query)),
        _ => {}
    }
    let args: Args = read(json)?;
    let id = args.id.as_str().unwrap_or_default();
    let number = args.id.as_f64();
    let owned: &[Option<f64>] = args.owned.as_deref().unwrap_or_default();
    match name {
        "championMatchups" => result(champion_matchups(db, id, &args.overrides)),
        "closestPage" => give(&args.ours.as_ref().and_then(|ours| closest_page(&args.pages, ours))),
        "championBrief" => give(&champion_brief(db.champion(id))),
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
        "allyTips" => give(&ally_tips(db, &args.me.clone().unwrap_or_default(), &args.allies)),
        "inferRoles" => give(&infer_roles(db, &args.picks)),
        _ => learning(name, &args),
    }
}
