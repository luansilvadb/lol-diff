//! The tooltip says what each of the game's numbers means: its tags name the damage type and the
//! control, the words around them when and how often it counts.

mod alternatives;
mod attacks;
mod boost;
mod claims;
mod control;
mod control_kind;
mod control_values;
mod count;
mod doubled;
mod floors;
mod hits;
mod internal;
mod lasting;
mod named;
mod passive;
mod qualifiers;
mod refunds;
mod repeats;
mod restores;
mod shields;
mod shred;
mod span;
mod spent;
mod states;
mod subject;
mod timing;
mod tokens;
mod totals;
mod unmarked;
mod untagged;
mod when;
mod whom;
mod words;

use gamedata::kit::{
    Boost, Control, CooldownRefund, Empowered, Factor, Formula, Hit, HitKind, Shred, Slot, Stat, State, Unresolved,
    When,
};
use lazy_regex::regex;

pub use tokens::{read as tokenize, Tooltip};
pub use unmarked::to_the_unmarked;
pub use whom::{helps, lands_after};

use crate::formula::{self, Context};
use crate::game::Spell;

#[derive(Default)]
pub struct Effects {
    pub hits: Vec<Hit>,
    pub controls: Vec<Control>,
    pub boosts: Vec<Boost>,
    pub states: Vec<State>,
    pub shreds: Vec<Shred>,
    pub refunds: Vec<CooldownRefund>,
    pub empowered: Option<Empowered>,
    pub target_cooldown: Option<Formula>,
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
    let parts: Vec<HitKind> =
        hits.iter().filter(|h| !matches!(h.when, When::Total | When::IfCondition)).map(|h| h.kind).collect();
    for hit in hits.iter_mut().filter(|h| h.when == When::Total && !parts.contains(&h.kind)) {
        hit.when = When::Always;
    }
}

pub use doubled::doubled_when_low;
pub use internal::{own as internal_cooldown, About, Wait};
pub use passive::trigger;
pub use qualifiers::{amount, Amount};
pub use restores::read as restores;

// What every damage hit shares: on-hit effects, critical strikes and magic-only shields.
fn mark(tooltip: &Tooltip, spell: Spell, hits: &mut [Hit]) {
    let everything: String =
        tooltip.sentences.iter().map(|s| s.text.as_str()).chain([tooltip.rules.as_str()]).collect::<Vec<_>>().join(" ");
    let on_hit = regex!(r"(?i)\bappl(?:y|ies|ying)\b[^.]{0,40}\bon-?hit").is_match(&everything)
        || spell.field("mApplyAttackEffect").and_then(|v| v.as_bool()).unwrap_or(false);
    let can_crit = regex!(r"(?i)\bcan (?:also )?(?:critically strike|crit)\b").is_match(&everything);
    for hit in hits {
        let damage = matches!(hit.kind, HitKind::Physical | HitKind::Magic);
        hit.on_hit = damage && on_hit;
        // The words are about weapons and shots; magic crits only where its formula says so.
        // A second figure named "...Crit" is this hit's own critical strike.
        let has_crit_figure = damage && can_crit && everything.contains(&format!("@{}Crit", hit.source));
        hit.crit = crits(hit) || (hit.kind == HitKind::Physical && can_crit) || has_crit_figure;
        hit.magic_only = hit.kind == HitKind::Shield && against_magic(tooltip, &hit.source);
    }
}

/// Everything `tooltip` says `spell` does.
pub fn read(ctx: &Context, tooltip: &Tooltip, spell: Spell, slot: Slot) -> Effects {
    let mut reading = hits::read(ctx, tooltip);
    untagged::read(ctx, tooltip, &mut reading);
    let controls = control::read(ctx, tooltip);
    mark(tooltip, spell, &mut reading.hits);
    shields::time(ctx, tooltip, &mut reading.hits);
    alternatives::read(tooltip, &mut reading.hits);
    alone_totals(&mut reading.hits);
    totals::read(tooltip, &mut reading.hits);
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
    let shredded = shred::read(ctx, tooltip);
    let boosts = boost::read(ctx, tooltip, slot, &shredded.claimed);
    let waits = crate::sheet::cooldown(spell, ctx.family, ctx.ranks);
    let (refunds, unread) = refunds::read(ctx, tooltip, slot, &waits);
    let mut unresolved = reading.unresolved;
    unresolved.extend(controls.unresolved.into_iter().chain(claimed));
    unresolved.extend(boosts.unresolved.into_iter().chain(shredded.unresolved).chain(unread));
    let mut boosts = boosts.boosts;
    boosts.extend(shredded.stolen);
    Effects {
        hits: reading.hits,
        controls: controls.controls,
        boosts,
        states: states::read(ctx, tooltip, spell, slot),
        shreds: shredded.shreds,
        refunds,
        empowered: repeats::empowered(ctx, tooltip),
        target_cooldown: internal::per_target(ctx, tooltip),
        unresolved,
    }
}
