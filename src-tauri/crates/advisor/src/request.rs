//! What is asked and what is answered. The crate keeps nothing between two calls: whatever it
//! needs from the last one comes back in the request.

use serde::{Deserialize, Serialize};

use crate::margin::Handicap;
use crate::next::Shop;
use crate::search::{Apart, Places};
use crate::stage::Situation;
use crate::timeline::Player;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Request {
    pub player: Player,
    pub situation: Situation,
    /// Items the path may use; None for every finished item and pair of boots in the catalog.
    /// Whoever knows the champion narrows this down.
    pub candidates: Option<Vec<u32>>,
    /// Which of them may be the first finished items.
    pub places: Places,
    /// Which of them do not go in the same build.
    pub apart: Apart,
    /// What else the build has to go with, what matters most first: ids of `apart` that are no
    /// item, as whoever asks names what was chosen besides items.
    pub going: Vec<u32>,
    /// How far ahead the rarer choices have to be.
    pub handicap: Handicap,
    /// `Advice::previous` of the last answer, handed back as it came.
    pub previous: Option<Previous>,
    /// Minute of my last purchase.
    pub last_purchase: Option<f64>,
    /// In base now: the path's first trip is this minute.
    pub in_base: bool,
}

/// The last recommendation and the state of the match it was weighed against.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Previous {
    pub order: Vec<u32>,
    /// What it said to buy with the gold there was.
    pub buy: Vec<u32>,
    pub minute: f64,
    pub earned: f64,
    pub owned: Vec<u32>,
    pub situation: Situation,
    /// Somebody in the match is another since: all of it is weighed again.
    pub reopened: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Advice {
    /// What is still to be completed, in order.
    pub order: Vec<u32>,
    /// The minute each target of `order` is expected to be ready, as far as the horizon goes.
    pub ready: Vec<(u32, f64)>,
    /// What to buy right now.
    pub shop: Shop,
    /// Seconds of fighting per fight, averaged over the rest of the match, over buying nothing.
    pub gain: f64,
    /// The best path that starts differently, and how far behind it is. Only after a search.
    pub runner_up: Option<(Vec<u32>, f64)>,
    /// Other paths as good as `order`, each with something none before it has, as far as the match
    /// gets along them. Only after a search.
    pub also: Vec<Vec<u32>>,
    /// The previous recommendation was kept.
    pub kept: bool,
    /// The boots that left it and those in their place, when nothing else of it changed: the ones
    /// before no longer go with what was bought.
    pub swapped: Option<(u32, u32)>,
    pub previous: Previous,
    /// Judge calls this answer took.
    pub calls: usize,
}
