//! Average total gold and level by minute and lane, and the projection from a real figure.
//!
//! Source: match timelines of 12 real games (120 players), averaged per minute and lane, fitted
//! with a 7-minute local line and pulled half of the way towards the mean of the four farming
//! lanes (support 15%), because the client names lanes wrongly now and then. Past minute 30 the
//! samples are few and biased to long games, so the slope of minutes 20 to 30 is carried on.

use crate::lane::Lane;

const MINUTES: [f64; 11] = [0.0, 1.5, 2.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0];

#[rustfmt::skip]
const GOLD: [[f64; 11]; 5] = [
    // Top, jungle, middle, bottom, support.
    [500.0, 500.0, 780.0, 1770.0, 3450.0, 5410.0, 7610.0, 9770.0, 12610.0, 15110.0, 17610.0],
    [500.0, 500.0, 820.0, 1820.0, 3540.0, 5520.0, 7770.0, 9980.0, 12430.0, 14760.0, 17090.0],
    [500.0, 500.0, 790.0, 1820.0, 3620.0, 5670.0, 8000.0, 10230.0, 12490.0, 14730.0, 16980.0],
    [500.0, 500.0, 810.0, 1840.0, 3630.0, 5740.0, 8090.0, 10300.0, 12780.0, 15130.0, 17470.0],
    [500.0, 500.0, 760.0, 1590.0, 3130.0, 4900.0, 6760.0, 8510.0, 10490.0, 12360.0, 14220.0],
];

#[rustfmt::skip]
const LEVEL: [[f64; 11]; 5] = [
    [1.0, 1.0, 2.2, 4.3, 7.1, 9.5, 11.8, 13.6, 15.7, 17.4, 18.0],
    [1.0, 1.0, 2.3, 4.3, 7.1, 9.4, 11.6, 13.5, 15.5, 17.2, 18.0],
    [1.0, 1.0, 2.3, 4.5, 7.4, 9.7, 11.9, 13.8, 15.6, 17.2, 18.0],
    [1.0, 1.0, 2.1, 4.1, 6.8, 9.0, 11.2, 13.1, 15.1, 17.0, 18.0],
    [1.0, 1.0, 1.8, 3.6, 6.1, 8.1, 10.1, 12.0, 13.9, 15.7, 17.0],
];

const MAX_LEVEL: f64 = 18.0;
/// A player ahead keeps earning faster, but only by part of the lead so far.
const PACE_EXPONENT: f64 = 0.5;
const PACE_RANGE: (f64, f64) = (0.7, 1.35);
/// Before these minutes everyone has about the same gold and a ratio says little.
const TRUST_FROM: f64 = 2.0;
const TRUST_FULL: f64 = 10.0;

fn curve(table: &[f64; 11], minute: f64) -> f64 {
    let minute = minute.max(0.0);
    let last = MINUTES.len() - 1;
    let above = MINUTES.iter().position(|&m| m >= minute).unwrap_or(last);
    let above = above.max(1);
    let (m0, m1) = (MINUTES[above - 1], MINUTES[above]);
    let (v0, v1) = (table[above - 1], table[above]);
    v0 + (v1 - v0) * (minute - m0) / (m1 - m0)
}

/// Total gold earned by an average player of this lane at this minute.
pub fn gold_at(lane: Lane, minute: f64) -> f64 {
    curve(&GOLD[lane.index()], minute)
}

pub fn level_at(lane: Lane, minute: f64) -> f64 {
    curve(&LEVEL[lane.index()], minute).min(MAX_LEVEL)
}

/// How fast this player earns against the average, from what they have earned so far.
pub fn pace(lane: Lane, now: f64, earned: f64) -> f64 {
    let trust = ((now - TRUST_FROM) / (TRUST_FULL - TRUST_FROM)).clamp(0.0, 1.0);
    let ratio = 1.0 + trust * (earned / gold_at(lane, now) - 1.0);
    ratio
        .max(0.0)
        .powf(PACE_EXPONENT)
        .clamp(PACE_RANGE.0, PACE_RANGE.1)
}

/// Total gold earned by minute `at`, for a player who had `earned` at minute `now`. The same for
/// me, for allies and for enemies, who go on shopping too.
pub fn projected_gold(lane: Lane, now: f64, earned: f64, at: f64) -> f64 {
    let more = gold_at(lane, at.max(now)) - gold_at(lane, now);
    earned + more * pace(lane, now, earned)
}

pub fn projected_level(lane: Lane, now: f64, level: f64, at: f64) -> f64 {
    (level + level_at(lane, at.max(now)) - level_at(lane, now)).clamp(1.0, MAX_LEVEL)
}
