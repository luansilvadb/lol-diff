//! One ability of the sheet, from its spell record, the records that serve it and its tooltip.

use gamedata::kit::{Ability, Boost, HitKind, Slot, Target, Unresolved};

use super::aim::{self, Aim};
use super::{fades, health_cost, leap, numbers, stops, upkeep};
use crate::formula::{self, algebra, Context};
use crate::game::{Records, Spell};
use crate::strings::Strings;
use crate::text;

/// The tooltip with its inclusions filled, and what of it the table lacks.
pub fn tooltip(strings: &Strings, spell: Spell) -> (String, Vec<Unresolved>) {
    let mut missing = Vec::new();
    for key in ["keyTooltip", "keyTooltipExtended", "keyTooltipExtendedBelowLine"] {
        let Some(found) = spell.string_key(key).and_then(|k| strings.get(k)) else {
            continue;
        };
        let expanded = strings.expand(found);
        missing.extend(
            expanded
                .missing
                .into_iter()
                .map(|key| Unresolved { what: "tooltip".to_string(), why: format!("the string table has no {key}") }),
        );
        if !text::tokenize(&expanded.text).sentences.is_empty() {
            let rules = spell.string_key("keyTooltipExtendedBelowLine").and_then(|k| strings.get(k));
            let rules = rules.filter(|_| key != "keyTooltipExtendedBelowLine").map(|r| strings.expand(r).text);
            return (format!("{}{}", expanded.text, rules.unwrap_or_default()), Vec::new());
        }
    }
    if missing.is_empty() {
        missing.push(Unresolved { what: "tooltip".to_string(), why: "the spell has no tooltip text".to_string() });
    }
    (String::new(), missing)
}

pub(crate) fn cooldown(spell: Spell, family: &[Spell], ranks: u8) -> Vec<f64> {
    // A data value the script applies is the real cooldown, whatever the record says.
    let faked = numbers::faked_cooldown(family, ranks);
    if faked.is_empty() {
        numbers::cooldown(spell, ranks)
    } else {
        faked
    }
}

// Two figures for one stat are one bonus said twice over (plain and empowered), never a sum.
fn mark_alternatives(boosts: &mut [Boost]) {
    for i in 1..boosts.len() {
        let (before, rest) = boosts.split_at_mut(i);
        if let Some(found) = rest.first_mut() {
            found.conditional |= before.iter().any(|b| b.stat == found.stat && b.ally == found.ally);
        }
    }
}

/// The wait between two procs of the passive, where its words give one.
pub fn passive_cooldown(records: &Records, strings: &Strings, spell: Spell) -> Option<text::Wait> {
    let family = records.family(spell);
    let ctx = Context { records: *records, family: &family, ranks: 1 };
    let (text, _) = tooltip(strings, spell);
    // The record's own list, past the token figures.
    let listed = numbers::cooldown(spell, 1).into_iter().find(|c| *c > 1.0 && *c != numbers::UNSAID_COOLDOWN);
    let named = || {
        ["PassiveCooldown", "Cooldown"].into_iter().find_map(|name| formula::shown(&ctx, name).ok().map(|c| c.formula))
    };
    let wait = text::internal_cooldown(&ctx, &text::tokenize(&text), listed.map(algebra::constant).or_else(named))?;
    (!wait.cooldown.terms.is_empty()).then_some(wait)
}

pub fn ability(records: &Records, strings: &Strings, spell: Spell, slot: Slot, form: Option<String>) -> Ability {
    let family = records.family(spell);
    let ranks = spell.ranks(slot);
    let ctx = Context { records: *records, family: &family, ranks };
    let (text, mut unresolved) = tooltip(strings, spell);
    let effects = text::read(&ctx, &text::tokenize(&text), spell, slot);
    unresolved.extend(effects.unresolved);
    let cost_text = spell.string_key("keyCost").and_then(|k| strings.get(k)).unwrap_or_default();
    let (cost, resource) = numbers::cost(records, spell, ranks, cost_text);
    let (cost, upkeep) = upkeep::upkeep(&ctx, cost_text, cost);
    let hurts = effects.hits.iter().any(|h| !matches!(h.kind, HitKind::Heal | HitKind::Shield));
    let plain: String = text::tokenize(&text).sentences.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
    let passive = slot == Slot::P;
    let mut hits = effects.hits;
    if passive {
        unresolved.extend(text::trigger(&text::tokenize(&text), &mut hits));
    }
    let waits = if passive { Vec::new() } else { cooldown(spell, &family, ranks) };
    let numbers::Ammunition { cooldown, charges, by_rank } = numbers::ammunition(spell, ranks, waits);
    if !passive && cooldown.is_empty() && charges.is_none() {
        // Said, so that no reader takes it for an ability it may cast without end.
        let why = "the game lists none: passive, toggled or limited by something else".to_string();
        unresolved.push(Unresolved { what: "cooldown".to_string(), why });
    }
    unresolved.dedup();
    let mut boosts = effects.boosts;
    mark_alternatives(&mut boosts);
    let mut controls = effects.controls;
    fades::average(&plain, &mut controls, &mut boosts);
    let depends = text::doubled_when_low(&text::tokenize(&text), &mut boosts);
    let dash = leap::leap(&ctx, spell, slot, &plain);
    let target = aim::target(spell, &plain, hurts || !controls.is_empty());
    let Aim { range, missile_speed, target, aimed, width } = Aim::new(&family, spell, target);
    // Still dodged as the line it is, but it reaches nobody else.
    let target = if aimed && stops::at_the_first(&plain) { Target::Single } else { target };
    // Nor do shots that each take whoever is nearest.
    let target = if target == Target::Line && stops::at_the_nearest(&plain) { Target::Single } else { target };
    let range = leap::own_reach(&plain, dash).or(range);
    let words = text::tokenize(&text);
    let helps = text::helps(spell, slot, target, &words, &hits, &effects.states);
    let lands_after = text::lands_after(&ctx, &words, &helps, &effects.states);
    Ability {
        slot,
        spell: spell.name.to_string(),
        form,
        ranks,
        cooldown,
        cooldown_share_by_level: Vec::new(),
        cost: if passive { Vec::new() } else { cost },
        resource: if passive { Default::default() } else { resource },
        health_cost: if passive { None } else { health_cost::health_cost(&ctx, cost_text) },
        upkeep: if passive { None } else { upkeep },
        cast_time: if passive { 0.0 } else { numbers::cast_time(spell) },
        quicker_cast: None,
        charge: numbers::charge(spell, &plain),
        channel: if passive { None } else { numbers::channel(spell) },
        range,
        range_by_rank: Vec::new(),
        missile_speed,
        target,
        aimed: aimed && !passive,
        width,
        lands_after,
        charges,
        dash,
        hits,
        depends,
        helps,
        either: false,
        banks: false,
        heals_off_dealt: false,
        controls,
        boosts,
        states: effects.states,
        charges_by_rank: by_rank,
        target_cooldown: effects.target_cooldown.and_then(|f| algebra::by_rank(&f)).unwrap_or_default(),
        cooldown_by_attack_speed: numbers::by_attack_speed(spell),
        empowered: effects.empowered,
        shreds: effects.shreds,
        refunds: effects.refunds,
        life_steal: None,
        heal_further: None,
        own_blow: false,
        comes_counted: false,
        unresolved,
    }
}
