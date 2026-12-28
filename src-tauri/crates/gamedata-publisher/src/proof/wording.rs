//! What only the words of gear tell about a promise: one the sheet keeps in a shape the promise has
//! no name for, and one the game took out of them.

use gamedata_kits::{promises, Promise};
use lazy_regex::{regex, Regex};

use super::atoms::Atoms;
use super::delivered;

// More damage to shields and to nothing else: no other rise beside it, nobody joined to them.
fn cuts_shields(said: &str) -> bool {
    let shields = regex!(r"(?:(?:increased|bonus|more|extra) )?damage (?:to|against) (?:enemy )?shields");
    let joined = regex!(
        r"§,? (?:and|or|as well as) (?:(?:to|against) )?(?:(?:enemy|low[- ]health|the) )*(?:champions|enemies|targets|monsters|minions)"
    );
    let rest = shields.replace_all(said, "§");
    rest != said && !joined.is_match(&rest) && !makes(&rest, Promise::Amplify)
}

// "+0.7% damage as true damage": true damage on top of what is dealt. Without a word that says it
// comes on top, the share only turns into true damage and nothing rises.
fn share_dealt_as_true(said: &str) -> bool {
    let on_top = regex!(
        r"(?:\+|\b(?:additional|extra|bonus) \+?)[\d.]+% (?:of (?:(?:the|your) )?)?damage as true damage|[\d.]+% (?:additional|extra|bonus) damage as true damage"
    );
    on_top.is_match(said)
}

type Said = fn(&str) -> bool;

/// The atom that keeps `promise` too, where the words say it this way.
fn shape(promise: Promise) -> Option<(&'static str, Said)> {
    match promise {
        // Shields that take more are shields that hold less, and no bonus on the damage says it.
        Promise::Amplify => Some(("effect ShieldBreak", cuts_shields)),
        // That much more damage, whatever its kind.
        Promise::TrueDamage => Some(("effect Amplify", share_dealt_as_true)),
        _ => None,
    }
}

// One sentence a line: what one sentence takes back, the next one may still promise.
fn sentences(words: &str) -> String {
    ["<br>", ". ", "; "].iter().fold(words.to_string(), |text, at| text.replace(at, "\n"))
}

fn makes(words: &str, promise: Promise) -> bool {
    promises(words).iter().any(|(made, _)| *made == promise)
}

/// Whether the sheet keeps `promise` in the shape every sentence that makes it speaks of.
pub(super) fn answers(promise: Promise, atoms: &Atoms, words: &str) -> bool {
    let Some((atom, said)) = shape(promise) else { return false };
    if !atoms.iter().any(|known| known.counted && known.what == atom) {
        return false;
    }
    let cut = sentences(words);
    let mut sentences = cut.lines().filter(|sentence| makes(sentence, promise)).peekable();
    sentences.peek().is_some() && sentences.all(|sentence| said(&sentence.to_lowercase()))
}

// The words that name the stat an atom, or a promise, is of.
fn stat(what: &str) -> Option<&'static Regex> {
    Some(match what {
        "boost Armor" => regex!(r"\b(?:armor|resistances)\b"),
        "boost MagicResist" => regex!(r"\b(?:magic resist(?:ance)?|resistances)\b"),
        "armor or magic resist" => regex!(r"\b(?:armor|magic resist(?:ance)?|resistances)\b"),
        "boost MoveSpeed" | "boost FlatMoveSpeed" | "move speed" => regex!(r"\b(?:move|movement) speed\b"),
        "boost AttackSpeed" | "attack speed" => regex!(r"\battack speed\b"),
        _ => return None,
    })
}

// Whether `words` say that the stat `what` is of is still gained. Only the stat as what is handed
// over counts: anywhere else it may be what something is worked out from, and a doubt accuses no one.
fn still_given(stat: &Regex, words: &str) -> bool {
    let stats = regex!(r"\b(?:armor|magic resist(?:ance)?|resistances|(?:move|movement|attack) speed)\b");
    let taken = regex!(
        r"\b(?:armor|magic(?: resist(?:ance)?)?)(?: and (?:armor|magic(?: resist(?:ance)?)?))? (?:penetration|reduction|shred)\b"
    );
    // The game writes an amount in several shapes, with tags around it; each one becomes "0".
    let tags = regex!(r"<[^>]*>");
    let amounts = regex!(r"\+?\d[\d.]*%?(?: melee / [\d.]+%? ranged| ?[-–] ?[\d.]+%?)?(?: \([^)]*\))?");
    // "§" is the stat asked about and "¤" another: what is handed over may be a list of them.
    let gained = regex!(
        r"\b(?:(?:gain|grant|giv)\w* (?:(?:you|yourself) )?|increas(?:es?|ing) your )(?:(?:a|an|up|to|additional|bonus|extra|increased|total|base|0) )*(?:(?:¤|0 (?:bonus )?\w+(?: \w+)?)(?:,? and|,) (?:(?:your|bonus|additional|0) )*)*§"
    );
    sentences(words).lines().any(|sentence| {
        let said = sentence.to_lowercase();
        let said = tags.replace_all(&said, "");
        let said = amounts.replace_all(&said, "0");
        let said = taken.replace_all(&said, "");
        let said = stat.replace_all(&said, "§");
        gained.is_match(&stats.replace_all(&said, "¤"))
    })
}

/// Whether `what`, which a sheet counted and counts no more, served only promises that the words
/// `before` made and the words `after` take back. A stat is still given only as `still_given` reads
/// it: the rules of a promise also take for given what is only reckoned with.
pub(super) fn taken_back(what: &str, before: &str, after: &str) -> bool {
    let told = |sentence: &str| promises(sentence).iter().any(|(made, _)| delivered::serves(*made, what));
    let serves = |words: &str| sentences(words).lines().any(told);
    let still = stat(what).map_or_else(|| serves(after), |stat| still_given(stat, after));
    serves(before) && !still
}
