//! Who the command line asks about.

use std::error::Error;

use fighters::{prepare, Person, Prepared, Sheets};

pub struct Asked {
    pub person: Person,
    pub items: Vec<(u32, f64)>,
}

/// Letters and digits only, so that "Kai'Sa" and "kaisa" are the same.
fn plain(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase()
}

/// An ordinary player reaches a level about this many minutes in.
pub fn minute_of(level: u8) -> f64 {
    f64::from(level) * 1.6
}

impl Asked {
    /// `<champion> <level> [items...]`; the option `--runes 8005,8014` gives runes by number, and
    /// `--spells 14,4` summoner spells; `--team` puts an ally beside them.
    pub fn read(sheets: &Sheets, words: &[&str]) -> Result<Self, Box<dyn Error>> {
        let [champion, level, rest @ ..] = words else {
            return Err("a champion and a level are needed".into());
        };
        let level: u8 = level.parse().map_err(|_| format!("{level} is not a level"))?;
        let mut asked = Self {
            person: Person {
                champion: champion_id(sheets, champion)?,
                level,
                minute: minute_of(level),
                alone: true,
                ..Default::default()
            },
            items: Vec::new(),
        };
        let mut rest = rest.iter();
        while let Some(word) = rest.next() {
            let mut numbers = || -> Result<Vec<u32>, Box<dyn Error>> {
                let list = rest.next().ok_or(format!("{word} needs numbers"))?;
                Ok(list.split(',').map(str::parse).collect::<Result<_, _>>()?)
            };
            match *word {
                "--team" => asked.person.alone = false,
                "--runes" => asked.person.runes = numbers()?,
                "--shards" => asked.person.shards = numbers()?,
                "--spells" => asked.person.spells = numbers()?,
                item => asked.items.push(item_of(sheets, item)?),
            }
        }
        Ok(asked)
    }

    pub fn prepared<'a>(&self, sheets: &'a Sheets) -> Result<Prepared<'a>, Box<dyn Error>> {
        Ok(prepare(sheets, &self.person).ok_or("no sheet for that champion")?)
    }
}

fn champion_id(sheets: &Sheets, name: &str) -> Result<String, Box<dyn Error>> {
    let wanted = plain(name);
    let found = sheets.champions().find(|c| plain(&c.id) == wanted);
    Ok(found.ok_or(format!("no champion called {name}"))?.id.clone())
}

fn item_of(sheets: &Sheets, word: &str) -> Result<(u32, f64), Box<dyn Error>> {
    let (name, units) = word.split_once('=').unwrap_or((word, "0"));
    let units: f64 = units.parse().map_err(|_| format!("{units} is not a number of units"))?;
    if let Ok(id) = name.parse() {
        return Ok((id, units));
    }
    let wanted = plain(name);
    let mut found: Vec<_> = sheets.items().filter(|item| plain(&item.name).contains(&wanted)).collect();
    found.sort_by_key(|item| (plain(&item.name) != wanted, item.name.len(), item.id));
    let item = found.first().ok_or(format!("no item called {name}"))?;
    Ok((item.id, units))
}
