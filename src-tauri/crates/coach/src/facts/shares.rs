//! What is compared: each player's share of what their team did, never the totals. How often
//! people fight and for how long is not for a fight simulator to know.

use super::{Deeds, Player};

/// The three measures, in the order of every `Shares`.
pub const MEASURES: [&str; 3] = ["damage dealt", "damage taken", "deaths"];
const TAKEN: usize = 1;
/// Place of the jungler in a team in the order of `LANES`.
const JUNGLER: usize = 1;

/// By measure, then by seat: the five of the first team and the five of the second, in the order
/// of `LANES`. `None` where nothing can be compared.
pub type Shares = [[Option<f64>; 10]; 3];

/// The file counts damage from monsters and minions as taken too. Most of it is the jungler's, who
/// lives on monsters, so the jungler is left out and the other four are compared with each other.
/// What minions did to those four stays in: nothing in the file tells it apart.
fn counts(measure: usize, seat: usize) -> bool {
    measure != TAKEN || seat % 5 != JUNGLER
}

fn shares(figures: [[f64; 10]; 3]) -> Shares {
    std::array::from_fn(|measure| {
        std::array::from_fn(|seat| {
            let team = seat / 5 * 5..seat / 5 * 5 + 5;
            let total: f64 = team
                .filter(|&other| counts(measure, other))
                .map(|other| figures[measure][other])
                .sum();
            let known = counts(measure, seat) && total > 0.0;
            known.then(|| figures[measure][seat] / total)
        })
    })
}

pub(super) fn simulated(deeds: &[[Deeds; 5]; 2]) -> Shares {
    let of = |figure: fn(&Deeds) -> f64| {
        std::array::from_fn(|seat: usize| figure(&deeds[seat / 5][seat % 5]))
    };
    shares([of(|d| d.dealt), of(|d| d.taken), of(|d| d.deaths)])
}

pub(super) fn real(players: &[&Player; 10]) -> Shares {
    shares([
        players.map(|p| p.damage_to_champions),
        players.map(|p| p.damage_taken),
        players.map(|p| p.d),
    ])
}

/// What guessing the same for everyone says: a fifth, or a quarter where the jungler is out.
pub(super) fn even(measure: usize) -> f64 {
    if measure == TAKEN {
        0.25
    } else {
        0.2
    }
}

/// Mean distance between two sets of shares for each measure; `None` where nothing compares.
pub(super) fn errors(one: &Shares, other: &Shares) -> [Option<f64>; 3] {
    std::array::from_fn(|measure| {
        let pairs = one[measure].iter().zip(&other[measure]);
        let apart: Vec<f64> = pairs
            .filter_map(|(a, b)| Some((a.as_ref()? - b.as_ref()?).abs()))
            .collect();
        (!apart.is_empty()).then(|| apart.iter().sum::<f64>() / apart.len() as f64)
    })
}
