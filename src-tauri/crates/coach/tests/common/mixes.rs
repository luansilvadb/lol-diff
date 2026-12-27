//! What does not go together, by the table that is kept with the code.

use coach::tested::{first_ability, keystone, Tested, KEPT};
use coach::{Lane, Typical};

pub fn kept() -> Typical {
    let tested: Tested = serde_json::from_str(KEPT).expect("the table reads");
    Typical {
        tested: Some(tested),
        ..Typical::default()
    }
}

/// The place of the basic ability an order finishes first.
pub fn finished_first(order: &str) -> Option<usize> {
    let done = |key: char| order.match_indices(key).nth(4).map(|(at, _)| at);
    let all = "QWE".chars().enumerate();
    let all = all.filter_map(|(place, key)| Some((done(key)?, place)));
    all.min().map(|(_, place)| place)
}

/// Every two things chosen for a champion that nobody chooses together: its items and boots, its
/// keystone and the ability it finishes first.
pub fn refused(
    tested: &Tested,
    (who, lane): (&str, Lane),
    order: &[u32],
    runes: &[u32],
    skills: &str,
) -> Vec<(u32, u32)> {
    let rune = runes.first().map(|&id| keystone(id));
    let ability = finished_first(skills).map(first_ability);
    let mut all: Vec<u32> = order.iter().copied().chain(rune).chain(ability).collect();
    all.sort_unstable();
    let items = tested.tried(who, lane).map(|tried| &tried.apart.0);
    let others = tested.choices(who, lane).map(|choices| &choices.apart.0);
    let pairs = items.into_iter().chain(others).flatten().copied();
    pairs
        .filter(|(a, b)| all.contains(a) && all.contains(b))
        .collect()
}
