//! The blows of an ability that only land sometimes, as part of what it always does.

use gamedata::kit::{Hit, When};

use super::parts::{joined, share};
use crate::words;

/// A blow and how often it is there.
type Sometimes = (Hit, f64);

/// Each blow that needs something, `named` with how often that happens, as what it comes to.
pub(super) fn settle(all: &mut Vec<Hit>, named: &[(String, f64)]) {
    let held_back: Vec<String> = all.iter().filter(|hit| waits(hit)).map(|hit| hit.source.clone()).collect();
    let (mut some, mut rest): (Vec<Sometimes>, Vec<Hit>) = Default::default();
    for hit in std::mem::take(all) {
        let often = named.iter().find(|(what, _)| *what == hit.source).map(|(_, times)| *times);
        // Where the sheet has the same blow twice, the one it holds back is the one that needs it.
        let mine = waits(&hit) || (hit.when == When::Always && !held_back.contains(&hit.source));
        match often.filter(|_| mine) {
            Some(times) => some.push((hit, times)),
            None => rest.push(hit),
        }
    }
    in_place_of(&mut rest, &mut some);
    for (mut hit, times) in some {
        // An attack it takes the place of cannot be taken in part.
        if !hit.replaces_attack {
            (hit.when, hit.on_hit) = (When::Always, hit.on_hit && hit.when == When::Always);
            hit.formula = share(&hit.formula, times);
        }
        rest.push(hit);
    }
    *all = rest;
}

/// Neither in every use, nor a sum of others, nor what [`super::super::low`] gives.
fn waits(hit: &Hit) -> bool {
    matches!(hit.when, When::AtBest | When::IfCondition | When::WithAlly) && hit.below.is_none()
}

/// The best case takes the place of the ordinary one so many times: of the blow of the same name
/// when there is one, of every ordinary one of its side otherwise. Those that are alike stay one
/// blow, worth something in between.
fn in_place_of(rest: &mut [Hit], some: &mut Vec<Sometimes>) {
    let ordinary: Vec<String> =
        rest.iter().filter(|hit| hit.when == When::Always).map(|hit| hit.source.clone()).collect();
    let side = |hit: &Hit| words::damage(hit.kind).is_some();
    let takes = |of: &Hit, hit: &Hit| {
        let its = of.source == hit.source || !ordinary.contains(&of.source);
        hit.when == When::Always && of.when == When::AtBest && its && side(of) == side(hit)
    };
    let missed = |hit: &Hit| some.iter().filter(|(of, _)| takes(of, hit)).map(|(_, times)| *times).reduce(f64::max);
    let missed: Vec<Option<f64>> = rest.iter().map(missed).collect();
    for (hit, times) in rest.iter_mut().zip(missed) {
        let Some(times) = times else { continue };
        let alike = |of: &Hit| takes(of, hit) && of.kind == hit.kind && of.timing == hit.timing && hit.count > 0.0;
        let instead = some.iter().position(|(of, _)| alike(of));
        if hit.replaces_attack && instead.is_none() {
            continue;
        }
        let less = share(&hit.formula, 1.0 - times);
        hit.formula = match instead.map(|at| some.remove(at)) {
            Some((of, often)) => joined(less, share(&of.formula, often * of.count / hit.count)),
            None => less,
        };
    }
}
