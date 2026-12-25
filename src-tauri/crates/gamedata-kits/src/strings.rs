//! The game's string table: tooltips by key, and `{{ }}` inclusions of one string in another.

use std::collections::HashMap;

use lazy_regex::regex;
use serde_json::Value as Json;

/// Strings that include one another must not loop.
const MOST_INCLUSIONS: usize = 60;

#[derive(Debug, Default)]
pub struct Strings {
    entries: HashMap<String, String>,
}

/// A tooltip with its inclusions filled in, and the keys the table does not have.
#[derive(Debug, Default)]
pub struct Expanded {
    pub text: String,
    pub missing: Vec<String>,
}

impl Strings {
    /// Keys are matched without case, as the game does.
    pub fn new(entries: impl IntoIterator<Item = (String, String)>) -> Self {
        Self { entries: entries.into_iter().map(|(key, value)| (key.to_lowercase(), value)).collect() }
    }

    /// The `lol.stringtable.json` of a locale.
    pub fn from_table(table: &Json) -> Self {
        let entries = table.get("entries").and_then(Json::as_object);
        Self::new(entries.into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))))
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.get(&key.to_lowercase()).map(String::as_str)
    }

    // A key may pick its string by a value of the match ("..._@IsEmpowered@"): the plain one first.
    fn included(&self, key: &str) -> Option<&str> {
        let choose = |n: &str| regex!(r"@[^@]*@").replace_all(key, n).into_owned();
        self.get(key).or_else(|| self.get(&choose("0"))).or_else(|| self.get(&choose("1")))
    }

    pub fn expand(&self, text: &str) -> Expanded {
        let mut out = Expanded { text: text.to_string(), missing: Vec::new() };
        for _ in 0..MOST_INCLUSIONS {
            let innermost = regex!(r"\{\{\s*([^{}]*?)\s*\}\}").captures(&out.text);
            let Some((whole, key)) = innermost.and_then(|c| Some((c.get(0)?.range(), c.get(1)?.as_str()))) else {
                break;
            };
            let replacement = match self.included(key) {
                Some(found) => found.to_string(),
                None => {
                    out.missing.push(key.to_string());
                    String::new()
                }
            };
            out.text.replace_range(whole, &replacement);
        }
        out
    }
}
