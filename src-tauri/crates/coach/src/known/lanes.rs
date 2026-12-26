//! Who plays which lane, where the caller does not say.

use advisor::Lane;
use fighters::Sheets;
use gamedata::Champion;

pub(crate) const LANES: [Lane; 5] = [
    Lane::Top,
    Lane::Jungle,
    Lane::Middle,
    Lane::Bottom,
    Lane::Support,
];

/// Percent of games credited to a champion in a lane it is not seen in, so that any team fits.
const UNSEEN: f64 = 0.01;

/// Percent of the games of this lane that are played with this champion.
pub(crate) fn rate(champion: &Champion, lane: Lane) -> f64 {
    let rates = champion.position_rates.as_ref();
    rates
        .and_then(|rates| {
            let named = rates
                .iter()
                .find(|(role, _)| Lane::from_role(role) == Some(lane))?;
            Some(*named.1)
        })
        .unwrap_or(0.0)
}

/// The lane a champion is played in most.
pub fn main_lane(sheets: &Sheets, champion: &str) -> Option<Lane> {
    let found = sheets
        .champions()
        .find(|c| c.id.eq_ignore_ascii_case(champion))?;
    let mut best = (f64::NEG_INFINITY, None);
    for lane in LANES {
        let rate = rate(found, lane);
        if rate > best.0 {
            best = (rate, Some(lane));
        }
    }
    best.1
}

/// What is known of a seat for this: the lane given, or the champion's rate in each one.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Claim {
    Given(Lane),
    Rates([f64; 5]),
    /// Nobody knows who plays it: it takes what is left.
    Open,
}

impl Claim {
    pub(crate) fn of(champion: Option<&Champion>, lane: Option<Lane>) -> Claim {
        match (lane, champion) {
            (Some(lane), _) => Claim::Given(lane),
            (None, Some(champion)) => Claim::Rates(LANES.map(|lane| rate(champion, lane))),
            (None, None) => Claim::Open,
        }
    }

    fn fits(&self, lane: Lane) -> f64 {
        match self {
            // Two players may both be given one lane; the second still has to go somewhere.
            Claim::Given(given) if *given == lane => 1e6,
            Claim::Given(_) => 1e-6,
            Claim::Rates(rates) => lane.of(rates).max(UNSEEN),
            Claim::Open => 1.0,
        }
    }
}

/// The lane of each of five seats: the arrangement that all the rates together like best. The
/// first of equals wins, so the same team is always arranged the same way.
pub(crate) fn assign(claims: &[Claim; 5]) -> [Lane; 5] {
    let mut best = (LANES, f64::NEG_INFINITY);
    place(claims, 0.0, &mut Vec::new(), &mut best);
    best.0
}

/// The seats of `claims` over the lanes nobody has `taken`.
fn place(claims: &[Claim], score: f64, taken: &mut Vec<Lane>, best: &mut ([Lane; 5], f64)) {
    let Some((claim, others)) = claims.split_first() else {
        if let (true, Ok(lanes)) = (score > best.1, taken.as_slice().try_into()) {
            *best = (lanes, score);
        }
        return;
    };
    for lane in LANES {
        if !taken.contains(&lane) {
            taken.push(lane);
            place(others, score + claim.fits(lane).ln(), taken, best);
            taken.pop();
        }
    }
}
