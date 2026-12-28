//! What the official words of an ability or of an effect say it does: the list a sheet has to
//! answer for. Only general words: nothing here knows a champion or an item by name, so that a
//! new one is read like the others.

mod rules;
mod said;

use lazy_regex::regex;

use crate::text::tokenize;

pub use said::{said, Said};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Promise {
    Physical,
    Magic,
    TrueDamage,
    Heal,
    Shield,
    Slow,
    Stun,
    Root,
    Airborne,
    Fear,
    Charm,
    Taunt,
    Silence,
    Suppress,
    Sleep,
    Execute,
    Refund,
    Stacks,
    Recast,
    Amplify,
    Penetration,
    Restore,
    Untargetable,
    Invulnerable,
    Revive,
    MoveSpeed,
    AttackSpeed,
    Resists,
    Reduction,
    Splash,
    Allies,
}

impl Promise {
    pub const ALL: [Promise; 31] = {
        use Promise::*;
        [
            Physical,
            Magic,
            TrueDamage,
            Heal,
            Shield,
            Slow,
            Stun,
            Root,
            Airborne,
            Fear,
            Charm,
            Taunt,
            Silence,
            Suppress,
            Sleep,
            Execute,
            Refund,
            Stacks,
            Recast,
            Amplify,
            Penetration,
            Restore,
            Untargetable,
            Invulnerable,
            Revive,
            MoveSpeed,
            AttackSpeed,
            Resists,
            Reduction,
            Splash,
            Allies,
        ]
    };
}

// The game's names of its numbers are not words of the tooltip: "@ExecuteDamage@" executes nobody.
fn plain(sentence: &str) -> String {
    let said = regex!(r"@[^@]*@").replace_all(sentence, "N");
    said.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

// What only looks like a promise. "Heals for 25% of physical damage dealt": the damage a share is
// taken of is dealt by other words. "Packmates become Untargetable": a bare plural that opens its
// clause is something else's doing, unlike "Elise and her Spiderlings become".
fn without_look_alikes(sentence: &str) -> String {
    let base = regex!(r"\bof (?:the |all )?(?:physical|magic|true) damage (?:dealt|taken)\b");
    let others = regex!(r"(^|[,;:] )(?:the )?[a-z]+s (?:become|are) untargetable\b");
    others.replace_all(&base.replace_all(sentence, "of damage"), "${1}").into_owned()
}

/// Every promise of `words`, each with the first sentence that makes it. Tags, if any, are read
/// through: a champion's tooltip and an item's plain text are the same to this.
pub fn promises(words: &str) -> Vec<(Promise, String)> {
    let rules = rules::all();
    let mut found: Vec<(Promise, String)> = Vec::new();
    for sentence in tokenize(words).sentences {
        let plain = plain(&sentence.text);
        let read = without_look_alikes(&plain);
        for (promise, says, unless) in &rules {
            let taken_back = unless.is_some_and(|unless| unless.is_match(&read));
            let alone = rules::needs(*promise).is_some_and(|beside| !beside.is_match(&read));
            let known = found.iter().any(|(known, _)| known == promise);
            if says.is_match(&read) && !taken_back && !alone && !known {
                found.push((*promise, plain.clone()));
            }
        }
    }
    found
}
