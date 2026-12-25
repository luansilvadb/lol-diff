//! Armor and magic resist the target loses. What the champion steals it also gains.

use gamedata::kit::{Boost, BoostStat, Formula, Scope, Shred, Stat, StatRef, Unresolved};
use lazy_regex::regex;

use super::tokens::{Sentence, Tooltip};
use super::words::{lower, markers, seconds_after, Marker};
use crate::formula::{self, algebra, Context};

#[derive(Default)]
pub struct Shredded {
    pub shreds: Vec<Shred>,
    /// The champion's gain from what it steals.
    pub stolen: Vec<Boost>,
    /// The values read here, which are no bonus of the champion's.
    pub claimed: Vec<String>,
    pub unresolved: Vec<Unresolved>,
}

/// Whether the number is about armor, magic resist or both.
fn resisted(before: &str, after: &str) -> Option<(bool, bool)> {
    let following = regex!(
        r"^\s*%?\s*(?:of (?:its|their|the target's) )?(?:bonus |total )?(armor and magic resist(?:ance)?|armor penetration|armor|magic resist(?:ance)?)\b"
    );
    let preceding = regex!(
        r"\b(armor and magic resist(?:ance)?|armor|magic resist(?:ance)?) (?:is |are )?(?:(?:reduced|lowered|shredded) )?by (?:up to |an additional )?$"
    );
    let found = following.captures(after).or_else(|| preceding.captures(before))?;
    let words = found.get(1)?.as_str();
    (!words.contains("penetration")).then(|| (words.starts_with("armor"), words.contains("magic")))
}

/// The last thing said to happen before the number is a taking, and not from the champion itself.
fn taken(before: &str) -> Option<&str> {
    let verbs = regex!(
        r"\b(?:gains?|gaining|grants?|granting|gives?|giving|increas\w+|remov\w+|reduc\w+|shred\w*|steals?|stealing|loses?|losing|lower\w*|corrod\w+|sunder\w*|decreas\w+)\b"
    );
    let last = verbs.find_iter(before).last()?.as_str();
    let given = ["gain", "grant", "giv", "increas"].iter().any(|v| last.starts_with(v));
    let own =
        regex!(r"\b(?:but loses|(?:he|she) loses|(?:his|her) (?:bonus )?(?:armor|magic resist))").is_match(before);
    (!given && !own).then_some(last)
}

// The words after the number time it; an earlier "for" belongs to a stun or a slow.
fn seconds(ctx: &Context, sentence: &Sentence, at: usize) -> Option<f64> {
    let said = seconds_after(ctx, sentence, "for|over|lasts|lasting", at).map(|(_, s)| s);
    let named = || {
        let names = ctx.family.iter().flat_map(|s| s.data_names());
        let name = names.into_iter().find(|name| {
            let name = name.to_ascii_lowercase();
            ["shredduration", "debuffduration", "reductionduration", "shredtimer"].iter().any(|w| name.ends_with(w))
        })?;
        ctx.data(name)
    };
    algebra::by_rank(&said.or_else(named)?)?.first().copied()
}

impl Shredded {
    fn one(&mut self, ctx: &Context, sentence: &Sentence, marker: &Marker) {
        let before = lower(sentence, 0..marker.range.start);
        let after = lower(sentence, marker.range.end..sentence.text.len());
        let Some((armor, magic)) = resisted(&before, &after) else { return };
        let Some(verb) = taken(&before) else { return };
        let Ok(value) = formula::shown(ctx, marker.name) else { return };
        let percent = value.percent || after.trim_start().starts_with('%');
        let amount = if percent { algebra::scale(value.formula, 0.01) } else { value.formula };
        self.claimed.push(marker.name.to_string());
        let Some(seconds) = seconds(ctx, sentence, marker.range.end) else {
            let why = "the game gives no duration".to_string();
            self.unresolved.push(Unresolved { what: format!("shred {}", marker.name), why });
            return;
        };
        if amount.terms.is_empty() {
            return;
        }
        if verb.starts_with("steal") {
            let resists = [(armor, BoostStat::Armor, Stat::Armor), (magic, BoostStat::MagicResist, Stat::MagicResist)];
            for (_, stat, of) in resists.into_iter().filter(|(taken, ..)| *taken) {
                let amount = stolen(&amount, of, percent);
                let duration = Some(algebra::constant(seconds));
                self.stolen.push(Boost { stat, amount, duration, ally: false, conditional: false });
            }
        }
        self.keep(armor.then(|| amount.clone()), magic.then_some(amount), percent, seconds);
    }

    // A second figure for a resist already taken is the empowered one.
    fn keep(&mut self, armor: Option<Formula>, magic: Option<Formula>, percent: bool, seconds: f64) {
        let armor = armor.filter(|_| self.shreds.iter().all(|s| s.armor.is_none()));
        let magic = magic.filter(|_| self.shreds.iter().all(|s| s.magic_resist.is_none()));
        if armor.is_some() || magic.is_some() {
            self.shreds.push(Shred { armor, magic_resist: magic, percent, seconds });
        }
    }
}

fn stolen(amount: &Formula, of: Stat, percent: bool) -> Formula {
    if !percent {
        return amount.clone();
    }
    let theirs = StatRef { stat: of, scope: Scope::Total, target: true };
    algebra::mul(amount.clone(), algebra::stat(theirs, vec![1.0]))
}

pub fn read(ctx: &Context, tooltip: &Tooltip) -> Shredded {
    let mut found = Shredded::default();
    for sentence in tooltip.sentences.iter().filter(|s| !s.upgraded) {
        for marker in markers(sentence) {
            found.one(ctx, sentence, &marker);
        }
    }
    found
}
