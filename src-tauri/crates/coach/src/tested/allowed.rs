//! What may be recommended to a champion in a lane. What somebody already has is not asked about:
//! the rule is only for what is told from here on.

use advisor::{Kind, Lane, Places, Request};
use gamedata::gear::GearStat;

use super::begun::begun;
use super::choices::Choices;
use super::keys::Keys;
use super::outset::Outset;
use super::table::{Tested, Tried};
use crate::advise::Question;
use crate::book::Book;
use crate::judge::MatchJudge;
use crate::known::Match;

/// So many of the finished items already tried have to give each stat of a new one: a new crit
/// item is for who builds crit, whatever the fights say of it on anybody else.
const ALIKE: usize = 4;

#[derive(Clone)]
pub(crate) struct Allowed<'a> {
    pub(super) book: &'a Book<'a>,
    /// `None` where nothing is known, and anything goes.
    pub(super) known: Option<(&'a Tested, &'a Tried)>,
    keys: Option<&'a Keys>,
    outset: Option<&'a Outset>,
    pub(super) choices: Option<&'a Choices>,
    /// What was chosen that is no item, as `choices` names it, the keystone first.
    pub(super) made: Vec<u32>,
    /// What a part that somebody has bought lets in as the next one, wherever it was tried.
    begun: Vec<u32>,
}

impl<'a> Allowed<'a> {
    pub fn to(book: &'a Book<'a>, champion: &str, lane: Lane) -> Allowed<'a> {
        let table = book.typical.tested.as_ref();
        let known = table.and_then(|table| Some((table, table.tried(champion, lane)?)));
        Allowed {
            book,
            known,
            keys: table.and_then(|table| table.keys(champion, lane)),
            outset: table.and_then(|table| table.outset(champion, lane)),
            choices: table.and_then(|table| table.choices(champion, lane)),
            made: Vec::new(),
            begun: Vec::new(),
        }
    }

    /// To me, with what I bring and the ability I am known to finish first.
    pub fn to_me(judge: &MatchJudge<'a>) -> Allowed<'a> {
        let (me, perks) = (&judge.me, &judge.me.perks);
        let keystone = perks.runes.first().copied();
        Allowed::to(judge.book, &me.champion, me.lane).choosing(keystone, perks.skills.first())
    }

    /// The same for me in a match, with what I am seen to hold.
    pub fn holding(self, known: &Match) -> Allowed<'a> {
        let goes = |id: u32, held: &[u32]| self.goes(id, held);
        let begun = self
            .known
            .map(|(_, tried)| begun(&self.book.catalog, tried, known, &goes));
        Allowed {
            begun: begun.unwrap_or_default(),
            ..self
        }
    }

    pub fn anything(&self) -> bool {
        self.known.is_none()
    }

    /// The orders of the abilities to choose from. `None` where nothing is known of them.
    pub fn keys(&self) -> Option<&'a Keys> {
        self.keys
    }

    /// Finished items, boots and what a match begins with are asked for. A pair nobody buys goes by
    /// the one it comes from.
    pub fn item(&self, id: u32) -> bool {
        let Some(item) = self.book.catalog.get(id) else {
            return true;
        };
        if matches!(item.kind, Kind::Starter | Kind::Jungle) {
            return self.begins(id, item.kind);
        }
        let Some((table, tried)) = self.known else {
            return true;
        };
        match item.kind {
            Kind::Finished => {
                let known = tried.items.contains(&id) || self.own(id);
                known || (table.is_new(id) && self.alike(tried, id))
            }
            Kind::Boots => !tried.unworn.contains(&id) || self.begun.contains(&id),
            Kind::BootsUpgrade => {
                let worn = !item.from.iter().any(|pair| tried.unworn.contains(pair));
                worn || self.begun.contains(&id)
            }
            _ => true,
        }
    }

    /// Where nothing of the kind was tried it is free: whoever is never seen in the jungle still
    /// needs the item of the jungle there.
    fn begins(&self, id: u32, kind: Kind) -> bool {
        let tried = self.outset.map_or(&[][..], |outset| &outset.items);
        let of = |id: &u32| self.book.catalog.get(*id).map(|item| item.kind);
        tried.contains(&id) || !tried.iter().any(|other| of(other) == Some(kind))
    }

    /// Which of `ids` may be the first finished items of a match.
    pub fn places(&self, ids: &[u32]) -> Places {
        let Some((table, tried)) = self.known else {
            return Places::default();
        };
        let ids = ids.iter().copied();
        Places {
            of: vec![tried.first.clone(), tried.second.clone()],
            anywhere: ids.clone().filter(|&id| table.is_new(id)).collect(),
            begun: ids.filter(|id| self.begun.contains(id)).collect(),
        }
    }

    /// Leaves in a question only what may be recommended, `kept` being what is worth weighing.
    pub fn narrow(&self, request: &mut Request, kept: &[u32]) {
        let kept = kept.iter().copied().filter(|&id| self.item(id));
        let kept: Vec<u32> = kept.collect();
        // An answer from before the table changed would be held on to as it is.
        if let Some(previous) = &mut request.previous {
            previous.order.retain(|&id| self.item(id));
        }
        request.places = self.places(&kept);
        request.apart = self.apart();
        request.going = self.made.clone();
        request.candidates = Some(kept);
    }

    /// Whether the champion already goes for every stat of an item. One without any says nothing
    /// of who it is for.
    fn alike(&self, tried: &Tried, id: u32) -> bool {
        let sheet = |id: u32| self.book.items.iter().find(|sheet| sheet.id == id);
        let gives = |id: u32, stat: &GearStat| {
            let sheet = sheet(id);
            sheet.is_some_and(|sheet| sheet.stats.contains_key(stat))
        };
        let usual = |stat: &GearStat| {
            let with = tried.items.iter().filter(|&&id| gives(id, stat));
            with.count() >= ALIKE
        };
        let stats = sheet(id).map(|sheet| &sheet.stats);
        stats.is_some_and(|stats| !stats.is_empty() && stats.keys().all(usual))
    }

    pub fn rune(&self, id: u32) -> bool {
        let known = self.known;
        known.is_none_or(|(_, tried)| tried.runes.contains(&id))
    }

    /// Whether these three, one of each row, were tried together.
    pub fn shards(&self, three: &[u32]) -> bool {
        let tried = self.outset.map_or(&[][..], |outset| &outset.shards);
        tried.is_empty() || tried.iter().any(|one| one == three)
    }

    pub fn spell(&self, id: u32) -> bool {
        let known = self.known;
        known.is_none_or(|(_, tried)| tried.spells.contains(&id))
    }
}

impl Question<'_> {
    /// Leaves only what is `allowed`, of all that is worth weighing: whoever tries several pages
    /// asks for the build of each.
    pub fn allow(&mut self, known: &Match, allowed: Allowed) {
        self.request.previous.clone_from(&known.previous);
        let allowed = allowed.holding(known);
        allowed.narrow(&mut self.request, &self.cut.kept);
    }
}
