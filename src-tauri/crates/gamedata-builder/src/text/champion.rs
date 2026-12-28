//! The champion texts the database derives from the game's longer ones: the short biography, the
//! tips and the name of what a spell costs.

use lazy_regex::{regex, Captures};

use super::plain;
use super::sentences::{without_nothing, NOTHING};
use crate::model::StringTable;

/// The longest the biography is before the dots, in characters.
const BLURB: usize = 253;
/// Biographies up to this long are shown whole: cut, with the dots, they would be no shorter.
const WHOLE: usize = 256;

/// The start of the biography in whole words, with "..." after it.
pub fn blurb(bio: &str) -> String {
    if bio.chars().count() <= WHOLE {
        return plain(bio);
    }
    let words = bio.match_indices(' ').map(|(at, _)| bio[..at].trim_end_matches([' ', '.', ',']));
    let start = words.take_while(|start| start.chars().count() <= BLURB).last().unwrap_or_default();
    format!("{}...", plain(start))
}

/// The names the tips of a champion have had, the newest first; `{}` stands for the champion.
const ALLY_TIPS: [&str; 3] = ["tips_{}", "game_character_tips_{}", "character_{}_tips"];
const ENEMY_TIPS: [&str; 3] = ["tips_{}_enemy", "game_character_opposing_tips_{}", "character_{}_opposingtips"];
/// Champions whose tips sit under names nobody has recovered, so the table lists them by the hash
/// of the name. A named entry, should one appear, is read before.
const UNNAMED_TIPS: [(&str, &str, &str); 1] = [("mel", "{220f55c3aa}", "{30dba4262e}")];

// One tip per <li>; a champion with a single tip may have it bare.
fn list(value: &str) -> Vec<String> {
    let tags = regex!(r"<[^>]+>");
    let tips = value.split("<li>").map(|tip| tags.replace_all(tip, "").into_owned());
    tips.filter(|tip| !tip.trim().is_empty()).collect()
}

fn tips_of(strings: &StringTable, patterns: &[&str], champion: &str, unnamed: Option<&str>) -> Vec<String> {
    let named = patterns.iter().find_map(|pattern| strings.get(&pattern.replace("{}", champion)));
    named.or_else(|| strings.get(unnamed?)).map(list).unwrap_or_default()
}

/// The tips for playing as the champion and against it.
pub fn champion_tips(strings: &StringTable, champion: &str) -> (Vec<String>, Vec<String>) {
    let champion = champion.to_lowercase();
    let unnamed = UNNAMED_TIPS.iter().find(|(name, ..)| *name == champion);
    let ally = tips_of(strings, &ALLY_TIPS, &champion, unnamed.map(|&(_, ally, _)| ally));
    let enemy = tips_of(strings, &ENEMY_TIPS, &champion, unnamed.map(|&(.., enemy)| enemy));
    (ally, enemy)
}

/// What a spell spends, from the client's line such as "@Cost@ @AbilityResourceName@". When the
/// database keeps the first figure apart (`kept`), the name is what follows it; else the whole line
/// is told. Each placeholder takes what `value` gives it, and what has no value outside a match
/// goes with what is said of it.
pub fn cost_type(cost: &str, kept: impl Fn(&str) -> bool, value: impl Fn(&str) -> Option<String>) -> String {
    let placeholder = regex!(r"@([^@]+)@");
    // A figure alone in parentheses is what the cost comes to at that moment of a match.
    let cost = regex!(r"\s*\(@[^@()]+@\)").replace_all(cost, "");
    let amount = placeholder.captures(&cost).filter(|first| kept(&first[1]));
    let from = amount.and_then(|first| first.get(0)).map_or(0, |amount| amount.end());
    let fill = |found: &Captures| value(&found[1]).unwrap_or_else(|| NOTHING.to_string());
    let filled = placeholder.replace_all(&cost[from..], fill);
    plain(&without_nothing(filled.into_owned()))
}
