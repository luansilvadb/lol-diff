//! "How it works", by the name of the effect. Numbers never live here: each recipe reads them
//! from the game's record.

mod amps;
mod assassin;
mod boots;
mod burn;
mod burst;
mod cleave;
mod consumable;
mod defense;
mod enchanter;
mod energized;
mod jungle;
mod lifeline;
mod mana;
mod on_hit;
mod quest;
mod spellblade;
mod starter;
mod tank;
mod wounds;

mod index;

pub use index::{recipe, unnamed};

use gamedata::gear::UtilityKind;

use crate::make::{Out, Read, Reader, Recipe};

// Three elixirs and the control ward share one heading and name none of their numbers.
fn consume(r: &Reader, out: &mut Out) -> Read<()> {
    if r.has("HealAmount") {
        consumable::potion(r, out)
    } else if r.text.contains("Tenacity") {
        consumable::elixir_of_iron(r, out)
    } else if r.text.contains("true damage") {
        consumable::elixir_of_sorcery(r, out)
    } else if r.text.contains("Physical Vamp") {
        consumable::elixir_of_wrath(r, out)
    } else if r.text.contains("Ward") {
        consumable::ward(r, out)
    } else {
        Err("a consumable nobody wrote down".to_string())
    }
}

// "Active" is the potion's drink and every trinket's and support item's ward.
fn active(r: &Reader, out: &mut Out) -> Read<()> {
    if r.has("HealAmount") {
        consumable::potion(r, out)
    } else {
        consumable::ward(r, out)
    }
}

/// Effects that only announce another one, which does the work.
fn announced(_: &Reader, _: &mut Out) -> Read<()> {
    Ok(())
}

/// Effects no fight counts: the sheet only names them.
fn other_utility(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Other, r.name, None);
    Ok(())
}
