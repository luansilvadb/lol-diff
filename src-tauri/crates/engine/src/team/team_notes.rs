//! Briefs for every champion in the game, the ally tips and both teams' compositions, for the
//! Draft view and the loading screen.

use gamedata::Champion;
use serde::{Deserialize, Serialize};

use super::ally_tips::{ally_tips, champion_of, AllyTip, Pick};
use super::briefs::{champion_brief, Brief};
use super::composition::{team_composition, Composition};
use crate::{Db, EngineError, Field, JsMap};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct TeamQuery {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<Pick>", optional = nullable))]
    pub me: Field<Pick>,
    // Without the player.
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<Vec<Option<Pick>>>", optional = nullable))]
    pub allies: Field<Vec<Option<Pick>>>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<Vec<Option<Pick>>>", optional = nullable))]
    pub enemies: Field<Vec<Option<Pick>>>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Compositions {
    pub allies: Option<Composition>,
    pub enemies: Option<Composition>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TeamNotes {
    #[cfg_attr(test, ts(type = "Record<string, Brief | null>"))]
    pub briefs: JsMap<Option<Brief>>,
    pub ally_tips: Vec<AllyTip>,
    pub composition: Compositions,
}

// A team that defaults to empty only when the property is absent.
fn seats<'a>(field: &'a Field<Vec<Option<Pick>>>, what: &'static str) -> Result<Vec<&'a Pick>, EngineError> {
    match field {
        Field::Absent => Ok(Vec::new()),
        Field::Null => Err(EngineError::MissingValue(what)),
        Field::Value(seats) => seats.iter().map(|seat| seat.as_ref().ok_or(EngineError::MissingValue(what))).collect(),
    }
}

// The known champions of one team, each once.
fn known<'a>(db: &'a Db, picks: &[&Pick]) -> Vec<&'a Champion> {
    let mut seen: Vec<&Field<String>> = Vec::new();
    let mut champions = Vec::new();
    for pick in picks {
        if !seen.contains(&&pick.champion_id) {
            seen.push(&pick.champion_id);
            champions.extend(champion_of(db, pick));
        }
    }
    champions
}

pub fn team_notes(db: &Db, query: &TeamQuery) -> Result<TeamNotes, EngineError> {
    let nobody = Pick::default();
    let me = match &query.me {
        Field::Absent => &nobody,
        Field::Null => return Err(EngineError::MissingValue("me")),
        Field::Value(me) => me,
    };
    let allies = seats(&query.allies, "allies")?;
    let enemies = seats(&query.enemies, "enemies")?;
    let everyone = [me].into_iter().chain(allies.iter().copied()).chain(enemies.iter().copied());
    let brief = |champion: &Champion| (champion.id.clone(), champion_brief(Some(champion)));
    let briefs = everyone.filter_map(|pick| champion_of(db, pick)).map(brief).collect();
    let mine: Vec<&Pick> = [me].into_iter().chain(allies.iter().copied()).collect();
    let composition = Compositions {
        allies: team_composition(&known(db, &mine)),
        enemies: team_composition(&known(db, &enemies)),
    };
    Ok(TeamNotes { briefs, ally_tips: ally_tips(db, me, allies.iter().copied()), composition })
}
