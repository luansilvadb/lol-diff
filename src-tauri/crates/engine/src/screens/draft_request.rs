//! The draft as the champion select screen shows it, and what it asks the engine: the lane
//! opponent, the counter query and the team query.

use serde::Deserialize;

use crate::team::{Pick, TeamQuery};
use crate::{CounterRequest, Db, Field, JsMap, LearningEntry, Names, Overrides, Pool};

const TEAM: usize = 5;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftSeat {
    #[serde(default)]
    pub champion_id: Option<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub role: Option<String>,
    #[serde(default)]
    pub is_me: bool,
    // A champion only hovered is not part of the team yet.
    #[serde(default)]
    pub hovering: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DraftRequest {
    // Followed from the client's champion select, or set by hand.
    pub live: bool,
    pub allies: Vec<DraftSeat>,
    pub enemies: Vec<DraftSeat>,
    pub bans: Vec<String>,
    #[cfg_attr(test, ts(type = "Role"))]
    pub my_role: String,
    // The enemy the player marked as lane opponent.
    #[serde(default)]
    pub marked: Option<String>,
    #[cfg_attr(test, ts(type = "Record<string, string[]>"))]
    pub pool: Pool,
    #[cfg_attr(test, ts(type = "Record<string, string[]>"))]
    pub overrides: Overrides,
    #[cfg_attr(test, ts(type = "Record<number, number>"))]
    pub mastery: JsMap<Option<f64>>,
    // Champion keys the client lets the player pick.
    #[cfg_attr(test, ts(type = "number[]"))]
    pub pickable_ids: Vec<Option<f64>>,
    // The version of the saved matches to learn from; 0 for none.
    #[serde(default)]
    pub history: u32,
}

fn id_of(seat: &DraftSeat) -> Option<&str> {
    seat.champion_id.as_deref().filter(|id| !id.is_empty())
}

fn ids<'a>(seats: impl Iterator<Item = &'a DraftSeat> + 'a) -> impl Iterator<Item = String> + 'a {
    seats.filter_map(id_of).map(str::to_string)
}

impl DraftRequest {
    pub fn enemy_ids(&self) -> Names {
        ids(self.enemies.iter()).map(Some).collect()
    }

    /// Who the player faces in lane, as far as the draft tells.
    pub fn opponent(&self, db: &Db) -> Option<String> {
        let mine = |seat: &&DraftSeat| seat.role.as_deref() == Some(self.my_role.as_str());
        if !self.live {
            return self.enemies.iter().find(mine).and_then(|seat| seat.champion_id.clone());
        }
        if let Some(marked) = self.marked.as_ref().filter(|id| !id.is_empty()) {
            if self.enemies.iter().any(|seat| seat.champion_id.as_ref() == Some(marked)) {
                return Some(marked.clone());
            }
        }
        let id = id_of(self.enemies.iter().find(|seat| id_of(seat).is_some() && mine(seat))?)?;
        // While enemies are still picking, an off-role guess (Teemo jungle) is not shown as the opponent.
        let rates = db.champion(id).and_then(|champion| champion.position_rates.as_ref());
        let complete = self.enemies.iter().filter(|seat| id_of(seat).is_some()).count() == TEAM;
        let played = rates.is_none_or(|rates| rates.get(self.my_role.as_str()).is_some_and(|&rate| rate > 0.0));
        (complete || played).then(|| id.to_string())
    }

    /// Every champion for the role against the opponent; `from_client` keeps to the champions the
    /// client lets the player pick.
    pub fn counters(
        &self, db: &Db, history: &[Option<LearningEntry>], opponent: Option<&str>, role: Option<&str>, from_client: bool,
    ) -> CounterRequest {
        let allies = self.allies.iter().filter(|seat| !seat.is_me && !seat.hovering);
        let mine = |id: &String| self.allies.iter().any(|seat| seat.is_me && seat.champion_id.as_ref() == Some(id));
        let picked = ids(self.allies.iter()).chain(ids(self.enemies.iter()));
        let excluded = picked.filter(|id| !mine(id)).chain(self.bans.iter().cloned());
        CounterRequest {
            role: Field::from(role.map(str::to_string)),
            enemy_id: Field::from(opponent.map(str::to_string)),
            ally_ids: Field::Value(ids(allies).map(Some).collect()),
            enemy_ids: Field::Value(self.enemy_ids()),
            exclude_ids: Field::Value(excluded.map(Some).collect()),
            pickable_ids: if from_client { Field::Value(self.pickable_ids.clone()) } else { Field::Null },
            pool: Field::Value(self.pool.clone()),
            mastery: Field::Value(self.mastery.clone()),
            overrides: Field::Value(self.overrides.clone()),
            history: Field::Value(history.to_vec()),
            limit: Field::Value(db.champions().len() as f64),
        }
    }

    /// The team notes written for `mine`: the player's champion, or the one in focus.
    pub fn team(&self, mine: Option<&str>) -> TeamQuery {
        let pick = |seat: &DraftSeat| {
            let champion = id_of(seat).map(str::to_string);
            let role = seat.role.clone().filter(|role| !role.is_empty());
            Some(Pick { champion_id: Field::from(champion), role: Field::from(role) })
        };
        let me = Pick { champion_id: Field::from(mine.map(str::to_string)), role: Field::Value(self.my_role.clone()) };
        TeamQuery {
            me: Field::Value(me),
            allies: Field::Value(self.allies.iter().filter(|seat| !seat.is_me).map(pick).collect()),
            enemies: Field::Value(self.enemies.iter().map(pick).collect()),
        }
    }
}
