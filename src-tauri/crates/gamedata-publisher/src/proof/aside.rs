//! What a `utility` entry of gear answers for: only words that speak of nothing a fight between
//! champions meets. One sentence about minions never stands for another about whoever is hit.

use gamedata_kits::{promises, Promise};
use lazy_regex::{regex, Regex};

use super::atoms::Atoms;

/// Whom the words that make a promise reach, from the least to the most a fight has to answer for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Reach {
    /// None of it reaches a champion.
    Elsewhere,
    /// The words name the other place and do not tell whether it is whom they reach.
    Unclear,
    Champions,
}

// The entries that may answer a promise, and the places away from champions that can govern it:
// being out of combat tells when one moves faster, never whom a hit lands on.
fn entries(promise: Promise) -> (&'static [&'static str], &'static [&'static str]) {
    use Promise::*;
    match promise {
        Physical | Magic | TrueDamage => (
            &["utility Structures", "utility Waveclear", "utility Jungle"],
            &["minion", "monster", "turret", "tower", "structure"],
        ),
        MoveSpeed => (&["utility OutOfCombatSpeed"], &["out of combat", "out-of-combat"]),
        _ => (&[], &[]),
    }
}

// Where the next clause may start, with its own subject and whom it reaches.
const JOINTS: [&str; 5] = [", and ", ", then ", ", but ", " and your ", " and at "];

// Stands for the other place as whom a hit lands on.
const HIT: char = '§';

// A place is whom a hit lands on after "to", "against" or "on", a whole list of them, or as who
// takes it. The list becomes one mark, so that its commas part nothing. A kill, a death or a hit
// that only sets something off is no target. What is left unmarked is what these rules cannot read.
fn marked(said: &str) -> String {
    let kills = regex!(r"\b(?:minion|monster|turret|tower|structure)s? (?:kill|death|takedown)s?\b");
    let landed = regex!(
        r"\b(?:to|against|versus|vs\.?|on) (?:(?:a|an|the|all|enemy|epic|large|small|neutral|jungle|nearby) )*(?:minion|monster|turret|tower|structure)s?(?:,? (?:(?:and|or) )?(?:(?:a|an|the|enemy|epic|large|neutral|jungle) )*(?:minion|monster|turret|tower|structure|ward)s?)*\b"
    );
    let takes = regex!(r"\b(?:minion|monster|turret|tower|structure)s? (takes?)\b");
    let sets = regex!(
        r"\b(killing|hitting) (?:(?:a|an|the|all|enemy|epic|large|small|neutral|jungle|nearby) )*(?:minion|monster|turret|tower|structure)s?\b|\b(?:minion|monster|turret|tower|structure)s? (dies?|died)\b"
    );
    let said = kills.replace_all(said, "kills");
    let said = landed.replace_all(&said, "§");
    let said = takes.replace_all(&said, "§ $1");
    sets.replace_all(&said, "$1$2").into_owned()
}

fn verb() -> &'static Regex {
    regex!(r"\b(?:deals?|gains?|grants?|takes?|restores?|heals?|increases?|reduces?|slows?|burns?|is|are)\b")
}

// The clauses of a sentence. A few words with no verb ("your Abilities") are part of the subject of
// what follows, and a piece that starts with a verb goes on with the subject before it.
fn clauses(said: &str) -> Vec<String> {
    let starts = regex!(r"^(?:(?:also|then) )?(?:deals?|gains?|grants?|takes?|restores?|heals?|increases?|burns?)\b");
    let cut = JOINTS.iter().fold(said.to_string(), |text, joint| text.replace(joint, "\n"));
    let mut all: Vec<String> = Vec::new();
    let subject = |last: &str| {
        let words = last.rsplit(", ").next().unwrap_or_default().split_whitespace().count();
        words <= 3 && !verb().is_match(last)
    };
    for piece in cut.lines() {
        match all.last_mut() {
            Some(last) if subject(last) || starts.is_match(piece) => {
                last.push_str(", ");
                last.push_str(piece);
            }
            _ => all.push(piece.to_string()),
        }
    }
    all
}

// A part that only tells when something happens: what it names need not be whom the hit reaches.
fn sets_off(part: &str, promise: Promise) -> bool {
    let trigger = regex!(r"^(?:when|whenever|if|upon|after|once|while)\b|\bkilling\b|\byou kill\b|\bdies\b");
    promise != Promise::MoveSpeed && trigger.is_match(part)
}

// A comma does not part what is done from whom it is done to: each part of a clause that promises
// has to name the other place before or with it, for what follows may only add to it ("increased
// against minions").
fn clause_reach(clause: &str, promise: Promise, names: &impl Fn(&str) -> bool, makes: &impl Fn(&str) -> bool) -> Reach {
    let (mut so_far, mut told_when) = (String::new(), false);
    let mut reach = Reach::Elsewhere;
    for part in clause.split(", ") {
        let earlier = so_far.len();
        if !sets_off(part, promise) || makes(part) {
            so_far.push_str(part);
            so_far.push(' ');
        } else {
            told_when |= names(part);
        }
        if !makes(part) {
            continue;
        }
        if !names(&so_far) {
            // What the place sets off may still land on it, unless the words move on to a next hit.
            let may = told_when && !part.contains("next");
            reach = reach.max(if may { Reach::Unclear } else { Reach::Champions });
        } else if promise != Promise::MoveSpeed && !names(part) && verb().is_match(&so_far[..earlier]) {
            // The place belongs to a statement of its own: whom this other one reaches is not told.
            reach = reach.max(Reach::Unclear);
        }
    }
    reach
}

fn sentence_reach(sentence: &str, promise: Promise, makes: &impl Fn(&str) -> bool) -> Reach {
    let said = sentence.to_lowercase();
    let places = entries(promise).1;
    let named = |text: &str| places.iter().any(|word| text.contains(word));
    let theirs = regex!(r"\benemy (?:[\w-]+ )?(?:minion|monster|turret|tower|structure)");
    let reached = theirs.replace_all(&said, "");
    if !named(&said) || ["champion", "enem", "target"].iter().any(|word| reached.contains(word)) {
        return Reach::Champions;
    }
    let moving = promise == Promise::MoveSpeed;
    let said = if moving { said } else { marked(&said) };
    // A place left unread: nothing is certain of such a sentence.
    if !moving && named(&said) {
        return Reach::Unclear;
    }
    if !moving && !said.contains(HIT) {
        // Every place was read and none is whom the hit lands on. Where the words tell when the
        // hit comes, the place only set it off.
        let when =
            regex!(r"\b(?:when|whenever|upon|if|after|once|next|kill(?:s|ed|ing)?|die[sd]?|death|stacks?|takedowns?)\b");
        return if when.is_match(&said) { Reach::Champions } else { Reach::Unclear };
    }
    let names = |text: &str| if moving { named(text) } else { text.contains(HIT) };
    let all = clauses(&said);
    all.iter().map(|clause| clause_reach(clause, promise, &names, makes)).max().unwrap_or(Reach::Champions)
}

/// Whom the parts of `words` that make `promise` reach; champions, where the sheet sets nothing
/// aside with a reason.
pub(super) fn reach(promise: Promise, atoms: &Atoms, words: &str) -> Reach {
    if !atoms.iter().any(|atom| entries(promise).0.contains(&atom.what.as_str())) {
        return Reach::Champions;
    }
    let cut = ["<br>", ". ", "; "].iter().fold(words.to_string(), |text, at| text.replace(at, "\n"));
    let makes = |clause: &str| promises(clause).iter().any(|(made, _)| *made == promise);
    let sentences = cut.lines().filter(|sentence| makes(sentence));
    sentences.map(|sentence| sentence_reach(sentence, promise, &makes)).max().unwrap_or(Reach::Champions)
}
