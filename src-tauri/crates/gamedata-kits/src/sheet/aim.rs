//! What an ability is aimed at and whether it moves the champion.

use gamedata::kit::{Dash, Target};
use lazy_regex::regex;

use crate::formula::{algebra, Context};
use crate::game::{Records, Spell};

pub fn target(spell: Spell, text: &str, hits_enemies: bool) -> Target {
    let text = text.to_lowercase();
    if !hits_enemies && regex!(r"\b(?:ally|allied)\b").is_match(&text) {
        return Target::Ally;
    }
    let line = spell.number("mLineWidth").is_some_and(|w| w > 0.0);
    match spell.targeting() {
        Some("Self") => Target::SelfCast,
        Some("SelfAoe" | "Area" | "AreaClamped" | "TerrainLocation") => Target::Area,
        Some("Cone") => Target::Cone,
        Some("Direction" | "DragDirection") => Target::Line,
        Some("Location" | "LocationClamped" | "TargetOrLocation" | "WallDetection") => {
            if line {
                Target::Line
            } else {
                Target::Area
            }
        }
        _ => Target::Single,
    }
}

/// Where a spell that hurts reaches, how fast it flies and what it is aimed at.
pub fn of(records: &Records, spell: Spell) -> (Option<f64>, Option<f64>, Target) {
    let speed = super::numbers::missile_speed(&records.family(spell));
    (super::numbers::range(spell), speed, target(spell, "", true))
}

fn distance(ctx: &Context, spell: Spell, goes_to_target: bool) -> Option<f64> {
    let names = ctx.family.iter().flat_map(|s| s.data_names());
    let named = names.into_iter().find(|name| {
        let name = name.to_ascii_lowercase();
        let moving = ["dash", "leap", "blink", "jump", "roll", "lunge", "teleport"].iter().any(|w| name.contains(w));
        moving && (name.ends_with("distance") || name.ends_with("range")) && !name.contains("attack")
    });
    let data = named.and_then(|name| algebra::by_rank(&ctx.data(name)?)?.first().copied());
    // The cast range is where a dash or blink ends only when the champion goes where it aims.
    let reach = || goes_to_target.then(|| super::numbers::range(spell)).flatten();
    data.or_else(reach).filter(|d| *d > 0.0 && *d <= 3000.0)
}

/// The champion's own movement, when the tooltip says it moves.
pub fn dash(ctx: &Context, spell: Spell, text: &str) -> Option<Dash> {
    let text = text.to_lowercase();
    let blink = regex!(r"\b(?:blinks|teleports|teleporting|blinking)\b").is_match(&text);
    let moves = regex!(
        r"\b(?:dashes|dashing|dash|leaps|leaping|lunges|lunging|tumbles|rolls a|vaults|jumps|charges forward|hops|swings around|pushing (?:her|him|them)(?:self)? backwards)\b"
    );
    // A dash the words give to an ally or an enemy is not the champion's.
    let others = regex!(r"\b(?:ally|allies|enemy|enemies|oathsworn) (?:can|may|to) (?:dash|leap)");
    if !blink && (!moves.is_match(&text) || others.is_match(&text)) {
        return None;
    }
    let goes =
        blink || regex!(r"\b(?:dashes|dashing|leaps|leaping|lunges|jumps|tumbles|hops|rolls|vaults)\b").is_match(&text);
    let recoil = text.contains("backwards");
    Some(Dash { distance: distance(ctx, spell, goes && !recoil), blink })
}
