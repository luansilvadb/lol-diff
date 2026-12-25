//! Counted in real matches told kill by kill (`coach often`): 10 matches, 882 kills. Leaving out
//! the three of them that were played oddly moves no figure by more than chance does.
//!
//! What can be counted is who died. A fight in which nobody does leaves no trace, so the number of
//! fights is the one in which that many people would die, by the simulator that judges them
//! (`DEADLY`).

use crate::lane::Lane;

/// Middle of the five minutes each column was counted over; the last is of all that came later.
const MINUTES: [f64; 7] = [2.5, 7.5, 12.5, 17.5, 22.5, 27.5, 35.0];
/// Deaths of a player a minute, over the five lanes: in encounters and in team fights.
const ENCOUNTERS: [f64; 7] = [0.022, 0.060, 0.082, 0.100, 0.083, 0.068, 0.048];
const TEAM_FIGHTS: [f64; 7] = [0.042, 0.080, 0.126, 0.190, 0.265, 0.280, 0.260];
/// How many times as many each lane has: top, jungle, middle, bottom, support.
const ENCOUNTERS_BY_LANE: [f64; 5] = [1.65, 0.95, 1.2, 0.65, 0.55];
const TEAM_FIGHTS_BY_LANE: [f64; 5] = [0.7, 1.05, 1.0, 1.1, 1.15];
/// Deaths a minute to those who share the lane, while there are lanes: pulled half of the way to
/// their mean, being 17 to 30 deaths each. Nobody shares the jungle.
const LANE: [f64; 5] = [0.077, 0.0, 0.068, 0.090, 0.080];
/// Such fights keep their pace, drop to a half around this minute, and are gone two or three later.
const LANE_END: (f64, f64) = (14.5, 1.2);
/// People a side in a team fight.
const PEOPLE: [f64; 7] = [2.9, 2.9, 3.05, 3.35, 3.5, 3.6, 3.7];
/// Shares of encounters: one against one, me alone against two, two of us against one, two against
/// two. Whoever has a lane alone is caught alone; the others come in twos. The minute changes
/// little.
const MET_ALONE: [f64; 4] = [0.24, 0.33, 0.32, 0.11];
const MET_IN_PAIRS: [f64; 4] = [0.09, 0.13, 0.62, 0.16];

/// Chance of dying in a lane trade, an encounter and a team fight as `coach` has them fought
/// (`coach facts` prints it). When the simulator changes, this does too.
pub(super) const DEADLY: [f64; 3] = [0.17, 0.32, 0.45];

fn curve(table: &[f64; 7], minute: f64) -> f64 {
    let last = MINUTES.len() - 1;
    let minute = minute.clamp(MINUTES[0], MINUTES[last]);
    let above = MINUTES.iter().position(|&m| m >= minute).unwrap_or(last);
    let above = above.max(1);
    let (from, to) = (MINUTES[above - 1], MINUTES[above]);
    let part = (minute - from) / (to - from);
    table[above - 1] + (table[above] - table[above - 1]) * part
}

/// Deaths a minute of a player of this lane in lane trades, encounters and team fights.
pub(super) fn deaths(lane: Lane, minute: f64) -> [f64; 3] {
    let at = lane.index();
    let laning = 1.0 / (1.0 + ((minute - LANE_END.0) / LANE_END.1).exp());
    [
        LANE[at] * laning,
        ENCOUNTERS_BY_LANE[at] * curve(&ENCOUNTERS, minute),
        TEAM_FIGHTS_BY_LANE[at] * curve(&TEAM_FIGHTS, minute),
    ]
}

/// People a side in the team fights of this minute.
pub fn people(minute: f64) -> f64 {
    curve(&PEOPLE, minute)
}

/// The kinds of encounter, by who finds whom. Usually the shares add up to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Met {
    /// I am found: alone by one, alone by two, and in company of one by two.
    pub found: [f64; 3],
    /// I find: alone one, with an ally one, and with an ally two.
    pub finds: [f64; 3],
}

impl Met {
    pub fn all(&self) -> f64 {
        self.found.iter().chain(&self.finds).sum()
    }
}

/// Two find one far more often than the other way round, so whoever is outnumbered was found.
/// Even numbers find each other as often as not.
pub(super) fn met(lane: Lane) -> Met {
    let [duel, outnumbered, ahead, pairs] = match lane {
        Lane::Top | Lane::Middle => MET_ALONE,
        Lane::Jungle | Lane::Bottom | Lane::Support => MET_IN_PAIRS,
    };
    Met {
        found: [duel / 2.0, outnumbered, pairs / 2.0],
        finds: [duel / 2.0, ahead, pairs / 2.0],
    }
}
