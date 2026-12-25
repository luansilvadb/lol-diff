//! Formulas and the things an ability does, one line each.

use gamedata::kit::{Boost, Control, Factor, Formula, Hit, Scope, StatRef, State, Timing};

pub fn number(x: f64) -> String {
    let text = format!("{x:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// "10/20/30", or the one value when every rank has it.
pub fn ranks(list: &[f64]) -> String {
    match list {
        [first, rest @ ..] if rest.iter().all(|x| x == first) => number(*first),
        _ => list.iter().map(|x| number(*x)).collect::<Vec<_>>().join("/"),
    }
}

fn stat(of: &StatRef) -> String {
    let scope = match of.scope {
        Scope::Total => "",
        Scope::Base => "base ",
        Scope::Bonus => "bonus ",
    };
    format!("{}{scope}{:?}", if of.target { "target " } else { "" }, of.stat)
}

fn factor(of: &Factor) -> String {
    match of {
        Factor::Stat(found) => stat(found),
        Factor::Stacks(name) => format!("stacks {name}"),
        Factor::Part(part) => format!("({})", formula(part)),
    }
}

/// Levels are shown by their ends: "L[20..270]" is 20 at level 1 and 270 at level 20.
pub fn formula(of: &Formula) -> String {
    let terms: Vec<String> = of
        .terms
        .iter()
        .map(|term| {
            let mut pieces = Vec::new();
            if term.level.is_empty() || term.coef != [1.0] {
                pieces.push(ranks(&term.coef));
            }
            if let (Some(first), Some(last)) = (term.level.first(), term.level.last()) {
                pieces.push(format!("L[{}..{}]", number(*first), number(*last)));
            }
            pieces.extend(term.factors.iter().map(factor));
            pieces.join(" * ")
        })
        .collect();
    let mut text = if terms.is_empty() { "0".to_string() } else { terms.join(" + ") };
    if !of.min.is_empty() {
        text += &format!(", at least {}", ranks(&of.min));
    }
    if !of.max.is_empty() {
        text += &format!(", at most {}", ranks(&of.max));
    }
    text
}

pub fn hit(of: &Hit) -> String {
    let timing = match &of.timing {
        Timing::Over(seconds) => format!("over {}s", formula(seconds)),
        Timing::Every { interval, seconds } => {
            let whole = seconds.as_ref().map_or(String::new(), |s| format!(" for {}s", formula(s)));
            format!("every {}s{whole}", number(*interval))
        }
        other => format!("{other:?}"),
    };
    let stands = of.seconds.as_ref().map_or(String::new(), |s| format!(" standing {}s", formula(s)));
    let marks = [(of.on_hit, "on-hit"), (of.crit, "crit"), (of.magic_only, "magic only")];
    let mut marks: Vec<&str> = marks.into_iter().filter_map(|(set, name)| set.then_some(name)).collect();
    if of.replaces_attack {
        marks.push("replaces the attack");
    }
    let line = format!(
        "hit {:?} {:?} {timing} x{} = {}{stands}  [{}] {}",
        of.kind,
        of.when,
        number(of.count),
        formula(&of.formula),
        of.source,
        marks.join(", ")
    );
    line.trim_end().to_string()
}

pub fn control(of: &Control) -> String {
    let mut text = format!("control {:?} {}s", of.kind, formula(&of.duration));
    if let Some(longest) = &of.longest {
        text += &format!(" up to {}s", formula(longest));
    }
    if let Some(strength) = &of.strength {
        text += &format!(" strength {}", formula(strength));
    }
    if of.conditional {
        text += " (conditional)";
    }
    text
}

pub fn boost(of: &Boost) -> String {
    let time = of.duration.as_ref().map_or(" for good".to_string(), |d| format!(" for {}s", formula(d)));
    let whom = if of.ally { " to an ally" } else { "" };
    let only = if of.conditional { " (conditional)" } else { "" };
    format!("boost {:?} {}{time}{whom}{only}", of.stat, formula(&of.amount))
}

pub fn state(of: &State) -> String {
    let time = of.seconds.as_ref().map_or(String::new(), |s| format!(" {}s", formula(s)));
    format!("state {:?}{time}", of.kind)
}
