//! Whether an ability moves the champion, how far, and what for.

use gamedata::kit::{Leap, LeapTo, Slot};
use lazy_regex::regex;

use crate::formula::{algebra, Context};
use crate::game::Spell;

/// Longer than any dash that is not a ride across the map.
const FARTHEST: f64 = 6000.0;

/// "If dashing to an ally, the distance of the dash is significantly increased".
fn farther_to_an_ally(text: &str) -> bool {
    regex!(r"\bdashing to an ally, the (?:distance|range) of the dash is (?:\w+ )?increased\b").is_match(text)
}

/// How far a key reaches whose dash is that far only with a friend to go to: its own dash.
pub fn own_reach(text: &str, leap: Option<Leap>) -> Option<f64> {
    leap.filter(|_| farther_to_an_ally(&text.to_lowercase())).and_then(|leap| leap.distance)
}

/// Where the longer one is the friend's, the record's free cast says how far it goes without one.
fn alone(ctx: &Context) -> Option<f64> {
    let names = ctx.family.iter().flat_map(|s| s.data_names());
    let free = names.into_iter().find(|name| {
        let name = name.to_ascii_lowercase();
        name.starts_with("freetargetrange") && !name.ends_with("ao")
    });
    free.and_then(|name| algebra::by_rank(&ctx.data(name)?)?.first().copied())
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
    // Where the record names no range, the game still casts it that far (Fiora's lunge).
    let own = || super::numbers::range(spell).or_else(|| super::numbers::unsaid_range(spell));
    let reach = || goes_to_target.then(own).flatten();
    data.or_else(reach).filter(|d| *d > 0.0 && *d <= FARTHEST)
}

fn to(spell: Spell, slot: Slot, text: &str) -> LeapTo {
    let to_an_ally = regex!(
        r"\b(?:dashes|dash|leaps|jumps|blinks|teleports) (?:to|between|towards?) (?:an?|the|(?:his|her) (?:target )?|target) ?(?:ally|allied)"
    );
    let onto_an_enemy = regex!(
        r"\b(?:dash(?:es|ing)?|leap(?:s|ing)?|lung(?:es|e|ing)|jumps?|charges?|pull(?:s|ing)? (?:himself|herself|themself|itself)) (?:\w+ ){0,2}?(?:to|at|onto|towards?|through|behind) (?:\w+ ){0,3}?(?:target|enemy|enemies|champion|prey)\b"
    );
    if regex!(r"\bbackwards\b").is_match(text) {
        LeapTo::Away
    } else if to_an_ally.is_match(text) {
        LeapTo::Ally
    // A key clicked on an enemy goes nowhere without one.
    } else if onto_an_enemy.is_match(text) || (slot != Slot::P && matches!(spell.targeting(), None | Some("Target"))) {
        LeapTo::Enemy
    } else {
        LeapTo::Free
    }
}

/// The champion's own movement, when the tooltip says it moves.
pub fn leap(ctx: &Context, spell: Spell, slot: Slot, text: &str) -> Option<Leap> {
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
    let to = to(spell, slot, &text);
    let free = farther_to_an_ally(&text).then(|| alone(ctx)).flatten();
    let distance = free.or_else(|| distance(ctx, spell, goes && to != LeapTo::Away));
    Some(Leap { distance, blink, to, with: None, barefoot: None })
}
