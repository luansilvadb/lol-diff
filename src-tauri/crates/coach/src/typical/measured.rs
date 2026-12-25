//! What the table says before anybody buys anything: who plays where, and what each champion is
//! like.

use advisor::Lane;
use fighters::Sheets;
use gamedata::gear::Gear;

use super::cast::{cast, Player, SEEN};
use super::traits::{ranks, traits, Traits};
use super::{lane_name, Extra, Typical};
use crate::book::champions;
use crate::known::{rate, LANES};
use crate::parallel;

/// A champion in a lane it is played in.
pub(super) struct Entry {
    pub champion: String,
    pub lane: Lane,
}

pub(super) fn entries(sheets: &Sheets) -> Vec<Entry> {
    let mut out = Vec::new();
    for champion in champions(sheets) {
        let rates = LANES.map(|lane| rate(champion, lane));
        let most = rates.iter().copied().fold(0.0, f64::max);
        for (lane, rate) in LANES.into_iter().zip(rates) {
            if rate >= SEEN || rate == most {
                out.push(Entry {
                    champion: champion.id.clone(),
                    lane,
                });
            }
        }
    }
    out
}

/// All who play a lane, each as often as it is played there.
pub(crate) fn everyone(sheets: &Sheets, lane: Lane) -> Vec<Extra> {
    let all = champions(sheets).into_iter().map(|champion| Extra {
        champion: champion.id.clone(),
        share: rate(champion, lane),
    });
    all.filter(|one| one.share >= SEEN).collect()
}

/// The table with nothing but what does not depend on who meets whom: the cast of each lane and
/// how champions level their abilities.
pub(super) fn measured(sheets: &Sheets, gear: &Gear, threads: usize) -> Typical {
    let all = champions(sheets);
    let traits = parallel::map(threads, &all, |c| traits(sheets, &c.id));
    let ranks = parallel::map(threads, &all, |c| ranks(sheets, &c.id));
    let traits = all.iter().zip(traits);
    let known: Vec<(&gamedata::Champion, Traits)> = traits
        .filter_map(|(c, traits)| Some((*c, traits?)))
        .collect();
    let mut table = Typical {
        patch: gear.patch.clone(),
        ranks: all.iter().map(|c| c.id.clone()).zip(ranks).collect(),
        ..Typical::default()
    };
    for lane in LANES {
        let players: Vec<Player> = known
            .iter()
            .filter(|(champion, _)| rate(champion, lane) >= SEEN)
            .map(|(champion, traits)| Player {
                champion: &champion.id,
                rate: rate(champion, lane),
                traits: *traits,
            })
            .collect();
        table
            .cast
            .insert(lane_name(lane).to_string(), cast(&players));
    }
    table
}
