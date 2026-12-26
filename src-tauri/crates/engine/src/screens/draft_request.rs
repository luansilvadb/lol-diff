//! The draft as the champion select screen shows it, and what it asks the engine: the lane
//! opponent, the counter query and the team query.

use coach::draft::{Draft, Taken};
use coach::Lane;
use serde::{Deserialize, Serialize};

use crate::team::{Pick, TeamQuery};
use crate::{CounterQuery, Db, Field, JsMap, LearningEntry, Names, Pool};

const TEAM: usize = 5;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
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

    fn lane_of(&self, seat: &DraftSeat, opponent: Option<&str>) -> Option<Lane> {
        let faced = seat.role.as_deref() == Some(self.my_role.as_str());
        match id_of(seat) {
            // Marked by the player, whatever lane was guessed.
            id if id.is_some() && id == opponent => Lane::from_role(&self.my_role),
            // A guess nobody believes, or one the mark took the lane from.
            _ if faced => None,
            _ => seat.role.as_deref().and_then(Lane::from_role),
        }
    }

    /// What the draft asks of the counters: everyone already picked, and what is known of the
    /// player. Live, only the champions the client lets the player pick.
    pub fn counters<'a>(&'a self, history: &'a [Option<LearningEntry>], opponent: Option<&'a str>) -> CounterQuery<'a> {
        let taken = |seat: &DraftSeat, lane| Some(Taken { champion: id_of(seat)?.to_string(), lane });
        let others = || self.allies.iter().filter(|seat| !seat.is_me);
        // Hovered, a champion is nobody's yet, but it is no suggestion for the player either.
        let hovered = ids(others().filter(|seat| seat.hovering));
        let allies = others().filter(|seat| !seat.hovering);
        let draft = Draft {
            lane: Lane::from_role(&self.my_role).unwrap_or_default(),
            allies: allies.filter_map(|seat| taken(seat, seat.role.as_deref().and_then(Lane::from_role))).collect(),
            enemies: self.enemies.iter().filter_map(|seat| taken(seat, self.lane_of(seat, opponent))).collect(),
            banned: self.bans.iter().cloned().chain(hovered).collect(),
        };
        CounterQuery {
            draft,
            role: &self.my_role,
            opponent,
            pickable: if self.live { &self.pickable_ids } else { &[] },
            pool: Some(&self.pool),
            mastery: Some(&self.mastery),
            history,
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
