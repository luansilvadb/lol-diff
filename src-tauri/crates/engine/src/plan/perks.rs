//! What to bring into the match: runes, shards and summoner spells. What the champion usually takes
//! is there at once; what this very match asks for is chosen by the same fights as the items.

use advisor::needed;
use coach::{perks_behind, try_advise_perks, Effort, Lane, Page};

use super::book::Book;
use super::question::ItemQuestion;
use super::steps::found;

const JUNGLE: &str = "JUNGLE";
const SMITE: u32 = 11;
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
    /// Chosen by the fights, and not only what is usual.
    fn weighed(&self) -> bool {
        self.reason.is_some_and(|key| key != USUAL)
    }

    /// What this match asks for. Those chosen for the same draft before stay unless what comes out is
    /// clearly better: whoever has applied a page does not do it again for nothing. None when it was
    /// called off.
    pub(super) fn chosen(&self, book: &Book, question: &ItemQuestion, effort: &Effort) -> Option<Perks> {
        let known = question.known(book);
        let advice = found(try_advise_perks(&book.sheets, &book.typical, &known, effort))?;
        let Some(advice) = advice else { return Some(self.clone()) };
        let parts = BEST_AT.into_iter().zip(advice.parts);
        let reason = parts.max_by(|(_, one), (_, other)| one.total_cmp(other)).map(|(key, _)| key);
        if self.weighed() {
            let Perks { runes, shards, spells, .. } = self.clone();
            let page = Page { runes, shards, spells, ..Page::default() };
            let behind = perks_behind(&book.sheets, &book.typical, &known, effort, &page, &advice);
            if behind.is_some_and(|behind| behind <= needed(advice.gain)) {
                return Some(Perks { reason, ..self.clone() });
            }
        }
        let Page { runes, shards, spells, .. } = advice.page;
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
