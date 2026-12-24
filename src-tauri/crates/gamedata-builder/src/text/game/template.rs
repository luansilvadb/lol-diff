//! `{{ Key }}` of a game string: another string of the table, which may name others. Some choose
//! by the owner's range (`@ChampRange@`: 1 melee, 2 ranged); both choices are kept.

use lazy_regex::{regex, Captures};

use super::Unsolved;
use crate::model::StringTable;

/// Bounded: strings that name each other must not loop.
const MAX_ROUNDS: usize = 40;

fn entry<'a>(table: &'a StringTable, key: &str) -> Result<&'a str, Unsolved> {
    table.get(key).ok_or_else(|| Unsolved::Other(format!("no string {key}")))
}

// The choices of a range string: two lone values become one marker with both; a string that shows
// both already is kept as the melee owner sees it.
fn by_range(key: &str, table: &StringTable, depth: u8) -> Result<String, Unsolved> {
    let choice = |range: &str| {
        let key = regex!(r"(?i)@ChampRange@").replace_all(key, range).into_owned();
        expand_at(&format!("{{{{{key}}}}}"), table, depth + 1)
    };
    let (melee, ranged) = (choice("1")?, choice("2")?);
    if melee == ranged {
        return Ok(melee);
    }
    let lone = regex!(r"^\s*%i:(?:melee|ranged)Active%\s*@([^@]+)@\s*$");
    match (lone.captures(&melee), lone.captures(&ranged)) {
        (Some(a), Some(b)) => Ok(format!("@{}|{}@", &a[1], &b[1])),
        _ if melee.contains("%i:ranged") => Ok(melee),
        _ => Err(Unsolved::Other(format!("the range choices of {key}"))),
    }
}

fn expand_at(text: &str, table: &StringTable, depth: u8) -> Result<String, Unsolved> {
    if depth > 4 {
        return Err(Unsolved::Other("strings that name each other".into()));
    }
    let innermost = regex!(r"\{\{\s*([^{}]*?)\s*\}\}");
    let mut text = text.to_string();
    for _ in 0..MAX_ROUNDS {
        let Some(found) = innermost.captures(&text) else { return Ok(text) };
        let (Some(whole), Some(key)) = (found.get(0), found.get(1)) else { return Ok(text) };
        let key = key.as_str();
        let replacement = if key.to_lowercase().contains("@champrange@") {
            by_range(key, table, depth)?
        } else {
            entry(table, key)?.to_string()
        };
        let range = whole.range();
        text.replace_range(range, &replacement);
    }
    Err(Unsolved::Other("strings that name each other".into()))
}

// "%i:meleeActive% @A@% / %i:rangedActive% @B@%", with or without tags, as one marker "@A|B@%".
fn pairs(text: &str) -> String {
    let pair = regex!(
        r"%i:melee(?:Active|Inactive)%(?:\s|<[^>]+>)*@([^@|\s]+)@(\s*%)?(?:\s*</[^>]+>)*\s*[/|]\s*%i:ranged(?:Active|Inactive)%(?:\s|<[^>]+>)*@([^@|\s]+)@(?:\s*%)?(?:\s*</[^>]+>)*"
    );
    let joined = |c: &Captures| format!("@{}|{}@{}", &c[1], &c[3], if c.get(2).is_some() { "%" } else { "" });
    pair.replace_all(text, joined).into_owned()
}

/// The string with every `{{ }}` replaced and the melee and ranged values paired.
pub(super) fn expand(text: &str, table: &StringTable) -> Result<String, Unsolved> {
    Ok(pairs(&expand_at(text, table, 0)?))
}
