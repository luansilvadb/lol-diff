//! Learning from the player's own match history. Matches with the same champion count, the
//! more similar the more they count (same lane opponent, shared enemies). Small samples are
//! pulled towards zero, so one game never decides a build.

use indexmap::IndexMap;
use serde::Serialize;

use crate::js::{number_to_string, round};
use crate::{EngineError, Field, JsMap, LearningEntry};

/// The match the lessons are for.
pub struct Context<'a> {
    pub enemy_id: Option<&'a str>,
    pub enemy_ids: &'a [Option<String>],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemLesson {
    pub bonus: f64,
    pub wins: u32,
    pub games: u32,
}

pub(super) fn entries(history: Option<&[Option<LearningEntry>]>) -> impl Iterator<Item = Result<&LearningEntry, EngineError>> {
    history.unwrap_or_default().iter().map(|g| g.as_ref().ok_or(EngineError::MissingValue("a history entry")))
}

fn similarity(g: &LearningEntry, context: &Context) -> Result<f64, EngineError> {
    let enemies = g.enemies.value().ok_or(EngineError::MissingValue("the enemies of a history entry"))?;
    let mut shared = 0u32;
    for enemy in enemies {
        let enemy = enemy.as_ref().ok_or(EngineError::MissingValue("an enemy of a history entry"))?;
        // An unknown champion (null) matches an unknown one in the request, as in TypeScript.
        let among = match &enemy.champion_id {
            Field::Absent => false,
            Field::Null => context.enemy_ids.iter().any(Option::is_none),
            Field::Value(id) => context.enemy_ids.iter().any(|e| e.as_ref() == Some(id)),
        };
        shared += u32::from(among);
    }
    let same_lane = context.enemy_id.is_some_and(|id| g.opponent_id.value().is_some_and(|o| o == id));
    Ok(1.0 + if same_lane { 1.5 } else { 0.0 } + 0.25 * f64::from(shared))
}

#[derive(Default)]
struct Tally {
    w: f64,
    l: f64,
    wins: u32,
    games: u32,
}

/// Item id -> bonus, wins and games, for the champion's finished items.
pub fn item_lessons(
    history: Option<&[Option<LearningEntry>]>,
    champion_id: &str,
    context: &Context,
) -> Result<JsMap<ItemLesson>, EngineError> {
    let mut tallies: IndexMap<String, Tally> = IndexMap::new();
    for g in entries(history) {
        let g = g?;
        let Some(&won) = g.win.value() else { continue };
        if g.champion_id.value().is_none_or(|id| id != champion_id) {
            continue;
        }
        let weight = similarity(g, context)?;
        let mut seen: Vec<String> = Vec::new();
        for id in g.items.value().into_iter().flatten() {
            // A null item ends up as the key NaN, as Number("null") does.
            let key = id.map_or_else(|| "NaN".to_string(), number_to_string);
            if seen.contains(&key) {
                continue;
            }
            let tally = tallies.entry(key.clone()).or_default();
            if won {
                tally.w += weight;
                tally.wins += 1;
            } else {
                tally.l += weight;
            }
            tally.games += 1;
            seen.push(key);
        }
    }
    let lesson = |(id, t): (String, Tally)| {
        let bonus = round((1.2 * (t.w - t.l)) / (t.w + t.l + 2.0) * 100.0) / 100.0;
        (id, ItemLesson { bonus, wins: t.wins, games: t.games })
    };
    Ok(tallies.into_iter().map(lesson).collect())
}
