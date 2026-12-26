//! What to bring into the match: runes, shards and summoner spells. What the champion usually takes
//! is there at once; what this very match asks for is chosen by the same fights as the items.

use coach::{try_advise_perks, Effort, Lane, Page};

use super::book::Book;
use super::question::ItemQuestion;
use super::steps::found;

const JUNGLE: &str = "JUNGLE";
const SMITE: u32 = 11;
/// Two pages this close are as good as each other: the share the table of usual builds goes by.
const TIE: f64 = 0.04;
/// Nobody says what a single piece is worth, and it never is much of a page of nine.
const DETAILS: usize = 1;
/// Why a page was chosen: where most of what it brings comes from. In the order of
/// `PerkAdvice::parts`.
const BEST_AT: [&str; 4] = ["loadout.why.lane", "loadout.why.encounter", "loadout.why.team", "loadout.why.outside"];
const USUAL: &str = "loadout.usual";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Perks {
    /// The six runes, the keystone first; empty for a champion the table does not know.
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
    /// The key of the text that says why these.
    pub reason: Option<&'static str>,
}

// A champion in a lane it is never seen in has the page of another one, and Smite is the jungle's.
fn spells(book: &Book, usual: &[u32], lane: Option<&str>) -> Vec<u32> {
    let jungle = lane == Some(JUNGLE);
    if lane.is_none() || usual.is_empty() || usual.contains(&SMITE) == jungle {
        return usual.to_vec();
    }
    let lane = lane.and_then(Lane::from_role).unwrap_or_default();
    let taken = book.typical.cast(lane).iter().filter_map(|extra| book.typical.build(&extra.champion, lane));
    taken.map(|build| &build.spells).find(|spells| spells.contains(&SMITE) == jungle).cloned().unwrap_or_default()
}

/// What the champion of the question usually brings.
pub(super) fn usual_perks(book: &Book, question: &ItemQuestion) -> Perks {
    let me = &question.me;
    let build = me.champion.as_deref().and_then(|id| book.usual(id, me.role.as_deref()));
    let Some(build) = build else { return Perks::default() };
    Perks {
        runes: build.runes.clone(),
        shards: build.shards.clone(),
        spells: spells(book, &build.spells, me.role.as_deref()),
        reason: Some(USUAL),
    }
}

impl Perks {
    fn keystone(&self) -> Option<&u32> {
        self.runes.first()
    }

    /// Whether `page` is this one but for a detail.
    fn is_about(&self, page: &Page) -> bool {
        let runes = page.runes.iter().filter(|id| !self.runes.contains(id)).count();
        // The same shard may be taken in two rows.
        let shards = page.shards.iter().zip(&self.shards).filter(|(one, other)| one != other).count();
        let whole = page.runes.len() == self.runes.len() && page.shards.len() == self.shards.len();
        let spells = page.spells.iter().all(|id| self.spells.contains(id));
        whole && spells && self.keystone() == page.runes.first() && runes + shards <= DETAILS
    }

    /// What this match asks for. These stay when what comes out is about as good: whoever has
    /// applied a page does not do it again for nothing. None when it was called off.
    pub(super) fn chosen(&self, book: &Book, question: &ItemQuestion, effort: &Effort) -> Option<Perks> {
        let advice = found(try_advise_perks(&book.sheets, &book.typical, &question.known(book), effort))?;
        let Some(advice) = advice else { return Some(self.clone()) };
        let parts = BEST_AT.into_iter().zip(advice.parts);
        let reason = parts.max_by(|(_, one), (_, other)| one.total_cmp(other)).map(|(key, _)| key);
        let ours = |page: &Page| page.runes.first() == self.keystone();
        let tied = advice.second.filter(|(page, behind)| ours(page) && *behind <= TIE * advice.gain);
        let page = match tied {
            Some((tied, _)) if !ours(&advice.page) => tied,
            _ => advice.page,
        };
        if self.is_about(&page) {
            return Some(Perks { reason, ..self.clone() });
        }
        let Page { runes, shards, spells, .. } = page;
        Some(Perks { runes, shards, spells, reason })
    }

    /// The question with these brought, unless it says itself what was.
    pub(super) fn on(&self, question: &ItemQuestion) -> ItemQuestion {
        let mut asked = question.clone();
        let me = &mut asked.me;
        let known = me.runes.is_some() || me.keystone.is_some();
        if !known && !self.runes.is_empty() {
            (me.runes, me.shards) = (Some(self.runes.clone()), Some(self.shards.clone()));
        }
        if me.spells.is_none() && self.spells.len() == 2 {
            me.spells = Some(self.spells.clone());
        }
        asked
    }
}
