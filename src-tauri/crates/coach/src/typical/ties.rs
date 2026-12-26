//! Builds as good as the usual one. Many are, within what a fight can tell, and which of them comes
//! out first turns with every small thing. Whoever stands for an unknown player goes by each of
//! them now and then, so that no answer hangs on which one it was.

use super::simple::Trial;
use super::table::Tied;
use super::Build;
use crate::judge::MatchJudge;

/// Other first items tried: with more, all three are often as good, and one more changes no line-up.
const OTHERS: usize = 2;

/// The builds that begin with another item and bring nearly as much as `build`: one that loses
/// `noise` of what it brings is not one of them any more, and gets there little by little.
pub(super) fn ties(judge: &MatchJudge, candidates: &[u32], build: &Build, noise: f64) -> Vec<Tied> {
    let trial = Trial::new(judge);
    let others = trial.openings(candidates, &build.order, OTHERS);
    let tried = others.into_iter().filter_map(|first| {
        let order = trial.order_after(candidates, Some(first));
        let behind = -trial.better(&order, &build.order);
        let weight = 1.0 - behind.max(0.0) / noise;
        (weight > 0.0).then_some((order, weight))
    });
    let tried: Vec<(Vec<u32>, f64)> = tried.collect();
    let all = 1.0 + tried.iter().map(|(_, weight)| weight).sum::<f64>();
    let tied = tried.into_iter().map(|(order, weight)| Tied {
        order,
        share: weight / all,
    });
    tied.collect()
}
