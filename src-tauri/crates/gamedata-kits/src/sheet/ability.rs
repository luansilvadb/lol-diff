//! One ability of the sheet, from its spell record, the records that serve it and its tooltip.

use gamedata::kit::{Ability, Boost, HitKind, Slot, Unresolved};

use super::{aim, numbers};
use crate::formula::Context;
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

fn ranks(slot: Slot, spell: Spell) -> u8 {
    match (slot, spell.listed_ranks()) {
        (Slot::P, _) => 1,
        (_, Some(listed)) if listed > 0 => listed,
        (Slot::R, _) => 3,
        _ => 5,
    }
}

fn cooldown(spell: Spell, family: &[Spell], ranks: u8) -> Vec<f64> {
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
            found.conditional = before.iter().any(|b| b.stat == found.stat && b.ally == found.ally);
        }
    }
}

pub fn ability(records: &Records, strings: &Strings, spell: Spell, slot: Slot, form: Option<String>) -> Ability {
    let family = records.family(spell);
    let ranks = ranks(slot, spell);
    let ctx = Context { records: *records, family: &family, ranks };
    let (text, mut unresolved) = tooltip(strings, spell);
    let effects = text::read(&ctx, &text::tokenize(&text), spell);
    unresolved.extend(effects.unresolved);
    let cost_text = spell.string_key("keyCost").and_then(|k| strings.get(k)).unwrap_or_default();
    let (cost, resource) = numbers::cost(records, spell, ranks, cost_text);
    let hurts = effects.hits.iter().any(|h| !matches!(h.kind, HitKind::Heal | HitKind::Shield));
    let plain: String = text::tokenize(&text).sentences.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
    let passive = slot == Slot::P;
    let mut hits = effects.hits;
    if passive {
        unresolved.extend(text::trigger(&text::tokenize(&text), &mut hits));
    }
    let charges = numbers::charges(spell, ranks);
    let cooldown = if passive { Vec::new() } else { cooldown(spell, &family, ranks) };
    if !passive && cooldown.is_empty() && charges.is_none() {
        // Said, so that no reader takes it for an ability it may cast without end.
        let why = "the game lists none: passive, toggled or limited by something else".to_string();
        unresolved.push(Unresolved { what: "cooldown".to_string(), why });
    }
    unresolved.dedup();
    let mut boosts = effects.boosts;
    mark_alternatives(&mut boosts);
    Ability {
        slot,
        spell: spell.name.to_string(),
        form,
        ranks,
        cooldown,
        cost: if passive { Vec::new() } else { cost },
        resource: if passive { Default::default() } else { resource },
        cast_time: if passive { 0.0 } else { numbers::cast_time(spell) },
        range: numbers::range(spell),
        missile_speed: numbers::missile_speed(&family),
        target: aim::target(spell, &plain, hurts || !effects.controls.is_empty()),
        charges,
        dash: aim::dash(&ctx, spell, &plain),
        hits,
        controls: effects.controls,
        boosts,
        states: effects.states,
        unresolved,
    }
}
