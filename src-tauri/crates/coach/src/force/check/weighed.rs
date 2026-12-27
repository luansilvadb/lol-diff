//! Two lists of one lane side by side, each champion counting for how well real matches know it.

/// A champion in both lists.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pick {
    /// What the engine says.
    pub said: f64,
    /// Wins in 100 over the usual pick, and the standard error of that.
    pub won: f64,
    pub error: f64,
}

/// Each champion and its weight.
pub(super) struct Weighed(pub Vec<(Pick, f64)>);

fn mean(all: &[(Pick, f64)], of: impl Fn(&Pick) -> f64) -> f64 {
    let sum: f64 = all.iter().map(|(pick, weight)| weight * of(pick)).sum();
    sum / total(all)
}

fn total(all: &[(Pick, f64)]) -> f64 {
    let sum: f64 = all.iter().map(|(_, weight)| weight).sum();
    sum.max(f64::MIN_POSITIVE)
}

/// How far champions really are from each other, squared: what they are apart, less what chance
/// alone would do.
fn apart(all: &[(Pick, f64)]) -> f64 {
    let usual = mean(all, |pick| pick.won);
    let seen = mean(all, |pick| (pick.won - usual).powi(2));
    (seen - mean(all, |pick| pick.error.powi(2))).max(0.0)
}

impl Weighed {
    pub fn new(picks: &[Pick]) -> Weighed {
        let even: Vec<(Pick, f64)> = picks.iter().map(|pick| (*pick, 1.0)).collect();
        let apart = apart(&even);
        let weight = |pick: &Pick| 1.0 / (apart + pick.error.powi(2)).max(1e-9);
        Weighed(picks.iter().map(|pick| (*pick, weight(pick))).collect())
    }
}

/// The part of what tells champions apart in the real list that is not chance.
pub(super) fn known(all: &Weighed) -> f64 {
    let real = apart(&all.0);
    let chance = mean(&all.0, |pick| pick.error.powi(2));
    real / (real + chance).max(f64::MIN_POSITIVE)
}

/// The correlation of the two lists.
pub(super) fn together(all: &Weighed) -> f64 {
    let all = &all.0;
    let (said, won) = (mean(all, |pick| pick.said), mean(all, |pick| pick.won));
    let both = mean(all, |pick| (pick.said - said) * (pick.won - won));
    let spread = |of: fn(&Pick) -> f64, usual: f64| mean(all, |pick| (of(pick) - usual).powi(2));
    let squares = spread(|pick| pick.said, said) * spread(|pick| pick.won, won);
    if squares > 0.0 {
        both / squares.sqrt()
    } else {
        0.0
    }
}

/// What the best and the worst quarter by the engine won over the lane.
pub(super) fn edges(all: &Weighed) -> [f64; 2] {
    let usual = mean(&all.0, |pick| pick.won);
    let mut order = all.0.clone();
    order.sort_by(|a, b| b.0.said.total_cmp(&a.0.said));
    let quarter = order.len().div_ceil(4);
    let (top, bottom) = (&order[..quarter], &order[order.len() - quarter..]);
    [top, bottom].map(|these| mean(these, |pick| pick.won) - usual)
}
