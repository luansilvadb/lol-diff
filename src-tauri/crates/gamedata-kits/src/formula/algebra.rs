//! Building and combining formulas. Numbers are rounded to shed the noise of the game's 32-bit
//! floats (0.35 is stored as 0.3499999940395355), which would also bloat the sheets.

use gamedata::kit::{Factor, Formula, StatRef, Term};

pub fn round(x: f64) -> f64 {
    (x * 100_000.0).round() / 100_000.0
}

/// One value when every rank has the same.
pub fn collapse(values: Vec<f64>) -> Vec<f64> {
    let values: Vec<f64> = values.into_iter().map(round).collect();
    match values.first() {
        Some(first) if values.iter().all(|v| v == first) => vec![*first],
        _ => values,
    }
}

fn zip(a: &[f64], b: &[f64], op: impl Fn(f64, f64) -> f64) -> Vec<f64> {
    let at = |list: &[f64], i: usize| list.get(i).or(list.last()).copied();
    (0..a.len().max(b.len())).map(|i| op(at(a, i).unwrap_or(1.0), at(b, i).unwrap_or(1.0))).collect()
}

fn term(coef: Vec<f64>, level: Vec<f64>, factors: Vec<Factor>) -> Formula {
    let coef = collapse(coef);
    let terms = if coef.iter().all(|c| *c == 0.0) { Vec::new() } else { vec![Term { coef, level, factors }] };
    Formula { terms, ..Default::default() }
}

pub fn per_rank(values: Vec<f64>) -> Formula {
    term(values, Vec::new(), Vec::new())
}

pub fn constant(x: f64) -> Formula {
    per_rank(vec![x])
}

/// A value at each champion level.
pub fn curve(levels: Vec<f64>) -> Formula {
    match collapse(levels) {
        flat if flat.len() == 1 => per_rank(flat),
        levels => term(vec![1.0], levels, Vec::new()),
    }
}

pub fn factor(factor: Factor) -> Formula {
    term(vec![1.0], Vec::new(), vec![factor])
}

pub fn stat(stat: StatRef, coef: Vec<f64>) -> Formula {
    term(coef, Vec::new(), vec![Factor::Stat(stat)])
}

fn unbounded(f: &Formula) -> bool {
    f.min.is_empty() && f.max.is_empty()
}

fn bounded_as_factor(f: Formula) -> Formula {
    if unbounded(&f) {
        return f;
    }
    factor(Factor::Part(Box::new(f)))
}

pub fn add(a: Formula, b: Formula) -> Formula {
    let mut sum = bounded_as_factor(a);
    for term in bounded_as_factor(b).terms {
        match sum.terms.iter_mut().find(|own| own.factors == term.factors && own.level == term.level) {
            Some(own) => own.coef = collapse(zip(&own.coef, &term.coef, |x, y| x + y)),
            None => sum.terms.push(term),
        }
    }
    sum.terms.retain(|t| t.coef.iter().any(|c| *c != 0.0));
    sum
}

pub fn mul(a: Formula, b: Formula) -> Formula {
    let (a, b) = (bounded_as_factor(a), bounded_as_factor(b));
    let mut product = Formula::default();
    for x in &a.terms {
        for y in &b.terms {
            let level = match (x.level.is_empty(), y.level.is_empty()) {
                (true, _) => y.level.clone(),
                (_, true) => x.level.clone(),
                _ => zip(&x.level, &y.level, |m, n| round(m * n)),
            };
            let factors = x.factors.iter().chain(&y.factors).cloned().collect();
            product = add(product, term(zip(&x.coef, &y.coef, |m, n| m * n), level, factors));
        }
    }
    product
}

pub fn scale(f: Formula, by: f64) -> Formula {
    mul(f, constant(by))
}

pub fn bounded(f: Formula, min: Vec<f64>, max: Vec<f64>) -> Formula {
    Formula { min, max, ..bounded_as_factor(f) }
}

/// The value of a formula that depends on nothing but the rank.
pub fn by_rank(f: &Formula) -> Option<Vec<f64>> {
    if !unbounded(f) || f.terms.iter().any(|t| !t.factors.is_empty() || !t.level.is_empty()) {
        return None;
    }
    Some(f.terms.iter().fold(vec![0.0], |sum, t| zip(&sum, &t.coef, |a, b| a + b)))
}
