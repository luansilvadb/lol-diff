//! What the totals of finished matches tell of how often people fight, and with how many.

use fighters::Sheets;
use serde::Serialize;

use super::super::Played;
use super::{place, seats};
use crate::book::Book;
use crate::typical::Typical;

/// Nobody has met anybody before this minute.
const FIRST: f64 = 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Totals {
    pub matches: usize,
    /// Deaths of a player per minute, on average and by lane.
    pub deaths: f64,
    pub lane_deaths: [f64; 5],
    /// How the kills of a match grow with its length: 1 when they come at the same pace all along.
    pub steady: f64,
    /// Allies credited with each kill besides the killer: at minute 0, and more for each minute.
    pub company: [f64; 2],
    /// The same by lane, on average over a match. Whoever is in a fight of `n` a side is credited
    /// with as many kills as it takes to make up for its own deaths, times those who share them:
    /// so it is takedowns over deaths, less one.
    pub lane_company: [f64; 5],
}

/// Slope and height of the line closest to `points`, each (x, y, weight).
fn line(points: &[(f64, f64, f64)]) -> [f64; 2] {
    let all: f64 = points.iter().map(|p| p.2).sum::<f64>().max(1e-9);
    let mean = |of: fn(&(f64, f64, f64)) -> f64| points.iter().map(|p| of(p) * p.2).sum::<f64>();
    let (x, y) = (mean(|p| p.0) / all, mean(|p| p.1) / all);
    let across: f64 = points.iter().map(|p| p.2 * (p.0 - x).powi(2)).sum();
    let along: f64 = points.iter().map(|p| p.2 * (p.0 - x) * (p.1 - y)).sum();
    let slope = if across > 1e-9 { along / across } else { 0.0 };
    [y - slope * x, slope]
}

/// `None` without a single match of two teams.
pub fn totals(sheets: &Sheets, typical: &Typical, all: &[Played]) -> Option<Totals> {
    let book = Book::new(sheets, typical);
    let mut out = Totals::default();
    let (mut minutes, mut paces, mut helped) = (0.0, Vec::new(), Vec::new());
    let (mut deaths, mut takedowns) = ([0.0; 5], [0.0; 5]);
    for played in all.iter().filter(|played| played.minutes > FIRST) {
        let Some(seats) = seats(&book, played) else {
            continue;
        };
        for (player, lane) in played.players.iter().zip(seats.lanes) {
            deaths[place(lane)] += player.d;
            takedowns[place(lane)] += player.k + player.a;
        }
        let sum = |of: fn(&super::super::Player) -> f64| played.players.iter().map(of).sum::<f64>();
        let kills = sum(|p| p.k);
        out.matches += 1;
        minutes += played.minutes - FIRST;
        paces.push((played.minutes.ln(), kills.max(1.0).ln(), 1.0));
        // The kills of a match are, on average, from its middle.
        let middle = (played.minutes + FIRST) / 2.0;
        helped.push((middle, sum(|p| p.a) / kills.max(1.0), kills));
    }
    if out.matches == 0 {
        return None;
    }
    // Two players of each lane.
    out.lane_deaths = deaths.map(|sum| sum / (2.0 * minutes));
    out.deaths = out.lane_deaths.iter().sum::<f64>() / 5.0;
    out.steady = line(&paces)[1];
    out.company = line(&helped);
    let shared = takedowns.iter().zip(deaths);
    for (company, (taken, died)) in out.lane_company.iter_mut().zip(shared) {
        *company = (taken / died.max(1.0) - 1.0).max(0.0);
    }
    Some(out)
}
