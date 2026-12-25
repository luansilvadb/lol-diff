use std::fmt::Write;

use combat::{Formula, Scope, Stat, Strike};

fn stat(stat: Stat, scope: Scope, target: bool) -> String {
    let whose = if target { "target's " } else { "" };
    let part = match scope {
        Scope::Total => "",
        Scope::Base => "base ",
        Scope::Bonus => "bonus ",
    };
    format!("{whose}{part}{stat:?}")
}

/// "20 + 0.6 AttackDamage (at least 5)"
pub(super) fn formula(of: &Formula) -> String {
    let mut parts = Vec::new();
    if of.flat != 0.0 || of.terms.is_empty() && of.per_stack == 0.0 {
        parts.push(short(of.flat));
    }
    if of.per_stack != 0.0 {
        parts.push(format!("{} per stack", short(of.per_stack)));
    }
    for term in &of.terms {
        let mut part = format!("{} {}", short(term.coef), stat(term.stat, term.scope, term.target));
        if let Some((second, scope, target)) = term.times {
            let _ = write!(part, " x {}", stat(second, scope, target));
        }
        parts.push(part);
    }
    let mut out = parts.join(" + ");
    if let Some(floor) = of.floor {
        let _ = write!(out, " (at least {})", short(floor));
    }
    if let Some(ceiling) = of.ceiling {
        let _ = write!(out, " (at most {})", short(ceiling));
    }
    out
}

/// Four significant figures or so.
pub(super) fn short(value: f64) -> String {
    let text = if value.abs() >= 100.0 {
        format!("{value:.0}")
    } else if value.abs() >= 1.0 {
        format!("{value:.2}")
    } else {
        format!("{value:.5}")
    };
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        text
    }
}

pub(super) fn strikes(hits: &[Strike]) -> String {
    let one = |hit: &Strike| {
        let crit = if hit.crit { " (crits)" } else { "" };
        format!("{:?} [{}]{crit}", hit.kind, formula(&hit.damage))
    };
    hits.iter().map(one).collect::<Vec<_>>().join(", ")
}
