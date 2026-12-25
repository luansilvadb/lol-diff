//! The champion texts the database derives from the game's longer ones: the short biography, the
//! tips and the name of what a spell costs.

use lazy_regex::regex;

use super::plain;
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

/// What a spell spends, from the client's line such as "@Cost@ @AbilityResourceName@": the first
/// placeholder is the amount, which the database keeps apart, and those after it show as "?".
pub fn cost_type(cost: &str) -> String {
    let placeholder = regex!(r"@[^@]+@");
    // "(@f2@)" is a figure the game works out during a match: there is none to show outside one.
    let cost = regex!(r"\s*\(@f[0-9]+@\)").replace_all(cost, "");
    match placeholder.find(&cost) {
        Some(amount) => plain(&placeholder.replace_all(&cost[amount.end()..], "?")),
        None => plain(&cost),
    }
}
