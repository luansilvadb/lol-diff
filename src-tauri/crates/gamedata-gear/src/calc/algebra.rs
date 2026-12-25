//! Formulas put together: the sums and products the game's calculation parts describe.

use gamedata::kit::{Factor, Formula, Stat, StatRef, Term};

pub fn round(value: f64) -> f64 {
    (value * 1e6).round() / 1e6
}

fn term(coef: f64, level: Vec<f64>, factors: Vec<Factor>) -> Formula {
    Formula { terms: vec![Term { coef: vec![round(coef)], level, factors }], min: Vec::new(), max: Vec::new() }
}

pub fn constant(value: f64) -> Formula {
    term(value, Vec::new(), Vec::new())
}

/// A value per champion level, 1 to 20.
pub fn curve(levels: Vec<f64>) -> Formula {
    let levels: Vec<f64> = levels.into_iter().map(round).collect();
    match levels.first() {
        Some(first) if levels.iter().all(|v| v == first) => constant(*first),
        _ => term(1.0, levels, Vec::new()),
    }
}

pub fn factor(factor: Factor) -> Formula {
    term(1.0, Vec::new(), vec![factor])
}

pub fn stat(stat: Stat, scope: gamedata::kit::Scope, target: bool) -> Formula {
    factor(Factor::Stat(StatRef { stat, scope, target }))
}

fn bounded_already(f: &Formula) -> bool {
    !f.min.is_empty() || !f.max.is_empty()
}

// A bounded formula must keep its bounds to itself: it goes in as one factor.
fn sealed(f: Formula) -> Formula {
    if bounded_already(&f) {
        factor(Factor::Part(Box::new(f)))
    } else {
        f
    }
}

pub fn add(a: Formula, b: Formula) -> Formula {
    let mut sum = sealed(a);
    sum.terms.extend(sealed(b).terms);
    sum
}

pub fn scale(f: Formula, by: f64) -> Formula {
    let mut f = sealed(f);
    for t in &mut f.terms {
        t.coef = t.coef.iter().map(|c| round(c * by)).collect();
    }
    f
}

fn plain_number(f: &Formula) -> Option<f64> {
    match f.terms.as_slice() {
        [t] if !bounded_already(f) && t.level.is_empty() && t.factors.is_empty() => t.coef.first().copied(),
        _ => None,
    }
}

fn times_term(t: &Term, other: &Term) -> Term {
    let coef = t.coef.first().copied().unwrap_or(0.0) * other.coef.first().copied().unwrap_or(0.0);
    let level = match (t.level.is_empty(), other.level.is_empty()) {
        (true, _) => other.level.clone(),
        (_, true) => t.level.clone(),
        _ => t.level.iter().zip(&other.level).map(|(a, b)| round(a * b)).collect(),
    };
    let factors = t.factors.iter().chain(&other.factors).cloned().collect();
    Term { coef: vec![round(coef)], level, factors }
}

pub fn mul(a: Formula, b: Formula) -> Formula {
    if let Some(by) = plain_number(&b) {
        return scale(a, by);
    }
    if let Some(by) = plain_number(&a) {
        return scale(b, by);
    }
    let a = sealed(a);
    let b = if b.terms.len() == 1 { sealed(b) } else { factor(Factor::Part(Box::new(b))) };
    let Some(by) = b.terms.first() else { return b };
    let terms = a.terms.iter().map(|t| times_term(t, by)).collect();
    Formula { terms, min: Vec::new(), max: Vec::new() }
}

pub fn clamp(f: Formula, floor: Option<f64>, ceiling: Option<f64>) -> Formula {
    let mut f = sealed(f);
    f.min = floor.into_iter().map(round).collect();
    f.max = ceiling.into_iter().map(round).collect();
    f
}
