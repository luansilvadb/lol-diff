//! How many times a key hits for damage, told as one atom for each hit, so that losing any of them
//! shows against the published sheet; and whether that speaks of a second cast.

use serde_json::Value;

use super::atoms;

fn text<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

fn hits(body: &Value) -> impl Iterator<Item = &Value> {
    body.get("hits").and_then(Value::as_array).into_iter().flatten()
}

fn damage(hit: &Value) -> bool {
    let kind = matches!(text(hit, "kind"), Some("Physical" | "Magic" | "True"));
    kind && !hit.get("formula").is_some_and(atoms::zero)
}

fn always(hit: &&Value) -> bool {
    damage(hit) && text(hit, "when") == Some("Always")
}

// What the fight counts of one ability: the ordinary hits, and with them the best cases that stand
// in only where it has no ordinary one. Told apart, or the stand-in would hide an ordinary one lost.
fn of_ability(ability: &Value) -> (usize, usize) {
    let needs = ability.get("depends").and_then(Value::as_array).into_iter().flatten();
    let needs: Vec<&str> = needs.filter_map(|part| text(part, "what")).collect();
    let needed = |hit: &Value| text(hit, "source").is_some_and(|source| needs.contains(&source));
    // What depends on something is there on average, and one for the low is there for them.
    let ordinary = |hit: &&Value| match text(hit, "when") {
        Some("Always" | "WithAlly" | "PerExtra") => true,
        Some("IfCondition") => hit.get("below").is_some() || needed(hit),
        Some("AtBest") => needed(hit),
        _ => false,
    };
    let count = hits(ability).filter(|hit| damage(hit)).filter(ordinary).count();
    let replaced = hits(ability).any(|hit| damage(hit) && (text(hit, "when") == Some("Always") || needed(hit)));
    let best = hits(ability).filter(|hit| damage(hit) && text(hit, "when") == Some("AtBest") && !needed(hit));
    (count, count + if replaced { 0 } else { best.count() })
}

// Every hit of damage anywhere in a piece, whatever list holds it; a sum of others is none.
fn of_piece(part: &Value) -> usize {
    let hit = text(part, "when").is_some_and(|when| when != "Total") && damage(part);
    let under: usize = match part {
        Value::Object(map) => map.values().map(of_piece).sum(),
        Value::Array(list) => list.iter().map(of_piece).sum(),
        _ => 0,
    };
    usize::from(hit) + under
}

// A second cast is often written as a hit that lands twice, or as a second hit of damage, whether
// the key or a piece of its own holds it. It takes a hit of the key that is always there: what a
// piece alone holds, or only a condition brings, proves no second use.
fn cast_twice(abilities: &[&Value], theirs: &[&Value], lands_twice: bool) -> bool {
    let own = abilities.iter().flat_map(|ability| hits(ability)).filter(always).count();
    let more = theirs.iter().flat_map(|body| hits(body)).filter(always).count();
    lands_twice || (own > 0 && own + more >= 2)
}

fn nth_of_all(nth: usize) -> String {
    match nth {
        1 => "one blow".to_string(),
        2 => "several".to_string(),
        _ => format!("several {nth}"),
    }
}

/// The atoms of the hits of `key`, of its abilities (every form, and even a copy) and of the pieces
/// of its own: a mark or a bonus the key merely sets off is no part of it.
pub(super) fn told(key: &str, abilities: &[&Value], pieces: &[(&str, &Value)]) -> Vec<String> {
    // A piece that names no key is the passive's, and so is the one wait that all awakened keys share
    // (`pieces::mechanics`): a hit handed from the passive to the keys it awakens is still the passive's.
    let its_own = |name: &str, body: &Value| {
        let named = ["slot", "release"].into_iter().find_map(|field| text(body, field));
        named.map_or(key == "P", |slot| slot == key) || (key == "P" && name == "Awakens")
    };
    let theirs: Vec<&Value> = pieces.iter().filter(|(name, body)| its_own(name, body)).map(|(_, body)| *body).collect();
    let held: usize = theirs.iter().map(|body| of_piece(body)).sum();
    let (ordinary, all) = abilities
        .iter()
        .map(|ability| of_ability(ability))
        .fold((held, held), |(ordinary, all), (more, most)| (ordinary + more, all + most));
    let mut every = abilities.iter().flat_map(|ability| hits(ability));
    let lands_twice = every.any(|hit| hit.get("count").and_then(Value::as_f64).is_some_and(|count| count > 1.0));
    // One more for a hit that lands twice, so that losing that shows as well.
    let all = if lands_twice { (all + 1).max(2) } else { all };
    let mut out: Vec<String> = (1..=all).map(nth_of_all).collect();
    out.extend((1..=ordinary).map(|nth| format!("ordinary hit {nth}")));
    out.extend(cast_twice(abilities, &theirs, lands_twice).then(|| "cast twice".to_string()));
    out
}
