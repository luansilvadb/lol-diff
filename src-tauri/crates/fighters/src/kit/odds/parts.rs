//! Parts of a sheet's formula, still a sheet's formula.

use gamedata::kit::{Factor, Formula, Term};

pub(super) fn plain(number: f64) -> Formula {
    Formula { terms: vec![Term { coef: vec![number], level: Vec::new(), factors: Vec::new() }], ..Default::default() }
}

/// So much of it.
pub(super) fn share(of: &Formula, times: f64) -> Formula {
    let mut out = of.clone();
    let coefs = out.terms.iter_mut().flat_map(|term| &mut term.coef);
    coefs.chain(&mut out.min).chain(&mut out.max).for_each(|number| *number *= times);
    out
}

/// Both together, each within bounds of its own. Two figures of the same blow meet theirs at about
/// the same time, so where both have one the sum keeps the sum of them.
pub(super) fn joined(one: Formula, other: Formula) -> Formula {
    if one.min.is_empty() == other.min.is_empty() && one.max.is_empty() == other.max.is_empty() {
        let (min, max) = (each(&one.min, &other.min), each(&one.max, &other.max));
        return Formula { terms: together(one.terms, other.terms), min, max };
    }
    Formula { terms: together(free(one), free(other)), ..Default::default() }
}

/// The terms of both; two on the same stats are one.
fn together(mut one: Vec<Term>, other: Vec<Term>) -> Vec<Term> {
    for term in other {
        match one.iter_mut().find(|own| own.level == term.level && own.factors == term.factors) {
            Some(own) => own.coef = each(&own.coef, &term.coef),
            None => one.push(term),
        }
    }
    one
}

/// The sums of two lists by rank; one that is shorter goes on as it ends.
fn each(one: &[f64], other: &[f64]) -> Vec<f64> {
    let at = |list: &[f64], n: usize| list.get(n).or(list.last()).copied().unwrap_or(0.0);
    (0..one.len().max(other.len())).map(|n| at(one, n) + at(other, n)).collect()
}

fn free(of: Formula) -> Vec<Term> {
    if of.min.is_empty() && of.max.is_empty() {
        return of.terms;
    }
    vec![Term { coef: vec![1.0], level: Vec::new(), factors: vec![Factor::Part(Box::new(of))] }]
}
