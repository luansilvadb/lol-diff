//! What one part of a sheet lacks and another part of the same champion answers for (a raise of the
//! damage, another key or a piece), and what only seems answered for.

use gamedata_kits::{at_the_nearest, promises, Promise};
use lazy_regex::regex;
use serde_json::{json, Value};

use super::atoms::{self, Atoms};
use super::champion::{carried, of_key, KEYS};
use super::{claims, delivered, pieces, Base};

/// One key of one champion, in the form whose words are asked about.
pub(super) struct Asked<'a> {
    pub base: &'a Base<'a>,
    pub id: &'a str,
    pub kit: &'a Value,
    pub key: &'a str,
    pub form: Option<&'a str>,
}

// "Deal an additional 20% damage dealt as magic damage": more damage, whatever its kind.
fn on_top(promise: Promise, sentence: &str, atoms: &Atoms) -> bool {
    let share =
        regex!(r"\b(?:additional|extra|bonus) [n\d.]+%? damage dealt (?:as )?(?:physical |magic |true )?damage\b");
    matches!(promise, Promise::Physical | Promise::Magic | Promise::TrueDamage)
        && share.is_match(sentence)
        && atoms.iter().any(|atom| atom.counted && atom.what == "boost Damage")
}

// "Reduce the Cooldown to 10 seconds", of a form that does wait less than the default one.
fn own_wait(asked: &Asked, sentence: &str) -> bool {
    let waits = |form: Option<&str>| {
        let same = |a: &&Value| a.get("form").and_then(Value::as_str) == form;
        let found = of_key(asked.kit, asked.key).find(same).and_then(|a| a.get("cooldown")?.as_array());
        found.into_iter().flatten().filter_map(Value::as_f64).collect::<Vec<_>>()
    };
    if asked.form.is_none() || !regex!(r"\breduces? the cooldown to [n\d.]+ seconds\b").is_match(sentence) {
        return false;
    }
    let (own, plain) = (waits(asked.form), waits(None));
    let longest = own.into_iter().reduce(f64::max);
    longest.zip(plain.into_iter().reduce(f64::min)).is_some_and(|(own, plain)| own < plain)
}

// "Reduces the remaining cooldown of Blast Shield": given back on the key by that name.
fn of_another(asked: &Asked, sentence: &str) -> bool {
    let Some(texts) = asked.base.parts.english.champions.get(asked.id) else { return false };
    let names = std::iter::once(&texts.passive.name).chain(texts.spells.iter().map(|spell| &spell.name));
    let mut others = KEYS.iter().zip(names).filter(|((key, _), _)| *key != asked.key);
    others.any(|((key, _), name)| {
        let name = name.to_lowercase();
        let said =
            sentence.contains(&format!("cooldown of {name}")) || sentence.contains(&format!("{name}'s cooldown"));
        said && delivered::broken(Promise::Refund, &carried(asked.kit, key)).is_none()
    })
}

/// Whether something else answers for `promise`: a raise of the damage, a shorter wait of the form
/// or another key. Never what another form counts: what one form does the other does not.
pub(super) fn answers(asked: &Asked, promise: Promise, sentence: &str, atoms: &Atoms) -> bool {
    let refund = promise == Promise::Refund && (own_wait(asked, sentence) || of_another(asked, sentence));
    refund || on_top(promise, sentence, atoms)
}

/// The words that give the wait back for more than the takedown the sheet gives it on: "Pouncing at
/// a Hunted enemy ... reduces this Ability's Cooldown" is another one, which nothing keeps.
pub(super) fn past_takedown(asked: &Asked, words: &str) -> Option<String> {
    let same = |a: &&Value| a.get("form").and_then(Value::as_str) == asked.form;
    let mut rest = of_key(asked.kit, asked.key).find(same)?.clone();
    let refunds = rest.as_object_mut()?.remove("refunds")?;
    if !refunds.as_array()?.iter().all(|one| one["on"] == "Takedown") {
        return None;
    }
    let mut others = walked(&rest);
    others.extend(pieces::mechanics(asked.kit, asked.key).into_iter().flat_map(|(_, body)| walked(body)));
    delivered::broken(Promise::Refund, &others)?;
    let kill = regex!(r"\b(?:kill\w*|takedown\w*|execut\w*|slay\w*|slain|dies|death)\b");
    let parts = words.split("<br>").flat_map(|part| part.split_inclusive(". "));
    let mut said = parts.flat_map(promises);
    said.find(|(promise, sentence)| *promise == Promise::Refund && !kill.is_match(sentence)).map(|(_, said)| said)
}

fn walked(body: &Value) -> Atoms {
    let mut atoms = Atoms::new();
    atoms::walk(body, &mut atoms);
    atoms
}

// The pieces that are the key's own doing: one that names it, and what it hands on to those beside
// its target. One it merely sets off is another key's.
fn handed_on<'a>(kit: &'a Value, key: &'a str) -> impl Iterator<Item = &'a Value> {
    let own = move |(name, body): &(&str, &Value)| {
        body.get("slot").and_then(Value::as_str) == Some(key)
            || *name == "Spreads" && body["on"] == json!([{ "Hit": key }])
    };
    pieces::mechanics(kit, key).into_iter().filter(own).map(|(_, body)| body)
}

/// Whether the control or the bonus `what`, which the fight leaves out of the key as conditional,
/// is counted handed on by one of its pieces.
pub(super) fn counted_beside(kit: &Value, key: &str, what: &str) -> bool {
    let named = [format!("control {what}"), format!("boost {what}")];
    let has = |atoms: Atoms| atoms.iter().any(|a| a.counted && named.contains(&a.what));
    handed_on(kit, key).any(|body| has(walked(body)))
}

/// Shots said to go at whoever is nearest reach one: an area a sheet counted for them before was a
/// misreading, and no loss.
pub(super) fn never_an_area(base: &Base, id: &str, key: &str, what: &str) -> bool {
    let slot = KEYS.iter().find(|(known, _)| *known == key).map(|(_, slot)| *slot);
    let text = slot.and_then(|slot| claims::short_text(base, id, slot));
    (what == "area" || what == delivered::name(Promise::Splash)) && text.is_some_and(|text| at_the_nearest(text))
}

/// A second cast is often written as a hit that lands twice, or as a second hit of damage, whether
/// the key or a piece of its own holds it: a mark or a bonus the key merely sets off is no part of
/// it. Every hit counts, of any form and even a copy, and each one past the second is told, so that
/// losing any of them shows.
pub(super) fn several(key: &str, abilities: &[&Value], pieces: &[(&str, &Value)]) -> impl Iterator<Item = String> {
    fn hits(body: &Value) -> impl Iterator<Item = &Value> {
        body.get("hits").and_then(Value::as_array).into_iter().flatten()
    }
    let damage = |hit: &&Value| {
        let kind = hit.get("kind").and_then(Value::as_str);
        matches!(kind, Some("Physical" | "Magic" | "True")) && hit.get("when").and_then(Value::as_str) == Some("Always")
    };
    // A piece that names no key is the passive's.
    let its_own = |body: &Value| {
        let named = ["slot", "release"].into_iter().find_map(|field| body.get(field)?.as_str());
        named.map_or(key == "P", |slot| slot == key)
    };
    let all = || abilities.iter().flat_map(|ability| hits(ability));
    let twice = all().filter_map(|hit| hit.get("count")?.as_f64()).any(|count| count > 1.0);
    let own = all().filter(damage).count();
    let theirs = pieces.iter().filter(|(_, body)| its_own(body));
    let more: usize = theirs.map(|(_, body)| hits(body).filter(damage).count()).sum();
    let told = if own > 0 { own + more } else { 0 };
    let told = if twice { (told + 1).max(2) } else { told };
    (2..=told).map(|nth| if nth == 2 { "several".to_string() } else { format!("several {nth}") })
}
