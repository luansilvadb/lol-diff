//! The tooltip says what each of the game's numbers means: its tags name the damage type and the
//! control, the words around them when and how often it counts.

mod attacks;
mod boost;
mod claims;
mod control;
mod control_kind;
mod control_values;
mod count;
mod floors;
mod hits;
mod passive;
mod qualifiers;
mod span;
mod states;
mod timing;
mod tokens;
mod untagged;
mod when;
mod words;

use gamedata::kit::{Boost, Control, Factor, Hit, HitKind, Stat, State, Unresolved, When};
use lazy_regex::regex;

pub use tokens::{read as tokenize, Tooltip};

use crate::formula::{self, Context};
use crate::game::Spell;

#[derive(Default)]
pub struct Effects {
    pub hits: Vec<Hit>,
    pub controls: Vec<Control>,
    pub boosts: Vec<Boost>,
    pub states: Vec<State>,
    pub unresolved: Vec<Unresolved>,
}

fn crits(hit: &Hit) -> bool {
    hit.formula
        .terms
        .iter()
        .flat_map(|t| &t.factors)
        .any(|f| matches!(f, Factor::Stat(s) if matches!(s.stat, Stat::CritChance | Stat::CritDamage)))
}

fn against_magic(tooltip: &Tooltip, source: &str) -> bool {
    let marker = format!("@{source}@");
    let said = tooltip.sentences.iter().filter_map(|s| s.text.split_once(&marker));
    said.into_iter().any(|(_, after)| regex!(r"(?i)^\s*magic (?:damage )?shield").is_match(after))
}

// "A total of X over 2 seconds" with nothing else to add up is the damage itself.
fn alone_totals(hits: &mut [Hit]) {
    let parts: Vec<HitKind> = hits.iter().filter(|h| h.when != When::Total).map(|h| h.kind).collect();
    for hit in hits.iter_mut().filter(|h| h.when == When::Total && !parts.contains(&h.kind)) {
        hit.when = When::Always;
    }
}

pub use passive::trigger;

/// Everything `tooltip` says `spell` does.
pub fn read(ctx: &Context, tooltip: &Tooltip, spell: Spell) -> Effects {
    let mut reading = hits::read(ctx, tooltip);
    untagged::read(ctx, tooltip, &mut reading);
    let controls = control::read(ctx, tooltip);
    let everything: String =
        tooltip.sentences.iter().map(|s| s.text.as_str()).chain([tooltip.rules.as_str()]).collect::<Vec<_>>().join(" ");
    let on_hit = regex!(r"(?i)\bappl(?:y|ies|ying)\b[^.]{0,40}\bon-?hit").is_match(&everything)
        || spell.field("mApplyAttackEffect").and_then(|v| v.as_bool()).unwrap_or(false);
    let can_crit = regex!(r"(?i)\bcan (?:also )?(?:critically strike|crit)\b").is_match(&everything);
    for hit in &mut reading.hits {
        let damage = matches!(hit.kind, HitKind::Physical | HitKind::Magic);
        hit.on_hit = damage && on_hit;
        hit.crit = crits(hit) || (damage && can_crit);
        hit.magic_only = hit.kind == HitKind::Shield && against_magic(tooltip, &hit.source);
    }
    alone_totals(&mut reading.hits);
    attacks::read(tooltip, &mut reading.hits);
    floors::read(ctx, tooltip, &mut reading.hits);
    let claimed = claims::read(tooltip, &reading.hits);
    let zeroed = reading.hits.iter().flat_map(|hit| {
        let names = formula::zeroed(ctx, &hit.source);
        names.into_iter().map(|name| Unresolved {
            what: format!("{:?} {}", hit.kind, hit.source),
            why: format!("the game's {name} is zero at every rank"),
        })
    });
    let claimed: Vec<Unresolved> = claimed.into_iter().chain(zeroed).collect();
    Effects {
        hits: reading.hits,
        controls: controls.controls,
        boosts: boost::read(ctx, tooltip),
        states: states::read(ctx, tooltip, spell),
        unresolved: reading.unresolved.into_iter().chain(controls.unresolved).chain(claimed).collect(),
    }
}
