//! What a screen asked, whole, as it is kept when the engine fails at it: the same can be asked
//! again, and nothing in it says who was playing.

use serde::{Deserialize, Serialize};

use super::{ChampionRequest, DraftFocusRequest, DraftRequest, History, LoadingRequest, MatchRequest, RolesRequest};
use crate::Field;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "screen", content = "asked", rename_all = "lowercase")]
pub enum ScreenRequest {
    /// `history`: the saved matches of the version the request names.
    Draft { request: DraftRequest, history: History },
    Focus { request: DraftFocusRequest, history: History },
    Champion(ChampionRequest),
    Match(MatchRequest),
    Loading(LoadingRequest),
    Roles(RolesRequest),
}

/// Down to the first digit. The exact points of a champion are on public lists, by a name.
fn rounded(points: f64) -> f64 {
    let unit = 10f64.powf(points.abs().log10().floor());
    if unit.is_normal() { (points / unit).trunc() * unit } else { points }
}

fn without_account(request: &mut DraftRequest, history: &mut History) {
    request.mastery = request.mastery.iter().map(|(key, points)| (key.to_string(), points.map(rounded))).collect();
    history.iter_mut().flatten().for_each(|game| game.id = Field::Absent);
}

// The game lists me among my allies, where I am found by name: who is the same person stays told.
fn without_names(request: &mut MatchRequest) {
    let mut seen: Vec<String> = Vec::new();
    let allies = request.allies.iter_mut().map(|ally| &mut ally.name);
    for name in std::iter::once(&mut request.me.name).chain(allies) {
        let place = seen.iter().position(|other| other == name).unwrap_or(seen.len());
        let label = format!("player {}", place + 1);
        let known = std::mem::replace(name, label);
        if place == seen.len() {
            seen.push(known);
        }
    }
}

impl ScreenRequest {
    /// The same question about nobody in particular: without the names of players, the ids of
    /// matches and the figures an account can be told by.
    pub fn nameless(mut self) -> Self {
        match &mut self {
            ScreenRequest::Draft { request, history } => without_account(request, history),
            ScreenRequest::Focus { request, history } => without_account(&mut request.draft, history),
            ScreenRequest::Match(request) => without_names(request),
            // Champions, lanes and seats.
            ScreenRequest::Champion(_) | ScreenRequest::Loading(_) | ScreenRequest::Roles(_) => {}
        }
        self
    }
}
