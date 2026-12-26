//! Everyone on the field at one minute of the match, and the fights of each scene.

use advisor::{paired, Held, Scene};
use combat::Fighter;

use super::field::Field;
use super::fight::Fight;
use super::ring::Ring;
use super::MatchJudge;
use crate::book::{Body, Book};
use crate::future::Actor;

pub(crate) struct Stage<'s> {
    minute: f64,
    /// Without a team around: what only helps company does nothing then.
    pub alone: Option<Body<'s>>,
    pub joined: Option<Body<'s>>,
    /// By `Scene::index`.
    pub fights: [Vec<Fight>; 3],
}

/// The mean margin of `fights`, for me alone and me in company.
fn sum(
    fights: &[Fight],
    alone: Option<&Body>,
    joined: Option<&Body>,
    held: &Held,
    ring: &Ring,
) -> f64 {
    let ready = |body: Option<&Body>, wanted: bool| -> Option<Fighter> {
        let any = fights.iter().any(|fight| fight.alone() == wanted);
        body.filter(|_| any).map(|body| body.judged(held))
    };
    let (alone, joined) = (ready(alone, true), ready(joined, false));
    let margins = fights.iter().filter_map(|fight| {
        let me = if fight.alone() { &alone } else { &joined };
        Some(fight.share * fight.margin(me.as_ref()?, ring))
    });
    margins.sum()
}

impl<'s> Stage<'s> {
    pub(super) fn new(judge: &MatchJudge<'s>, minute: f64) -> Stage<'s> {
        let field = Field { judge, minute };
        let (book, me) = (judge.book, &judge.me);
        let alone = book.body(me, minute, true);
        let usual = alone
            .as_ref()
            .map(|body| body.with(&me.held_at(book, minute)));
        let encounters = usual.map(|usual| field.encounters(&usual));
        Stage {
            minute,
            alone,
            joined: book.body(me, minute, false),
            fights: [field.lane(), encounters.unwrap_or_default(), field.teams()],
        }
    }

    pub(super) fn margin(&self, held: &Held, scene: Scene, ring: &Ring) -> f64 {
        let (alone, joined) = (self.alone.as_ref(), self.joined.as_ref());
        sum(scene.of(&self.fights), alone, joined, held, ring)
    }

    /// The margin of each scene in `counted`, for me with other runes, spells or ranks. Whoever is
    /// in the fights stays the same.
    pub fn margins_as(
        &self,
        me: &Actor,
        book: &Book,
        held: &Held,
        counted: [bool; 3],
        ring: &Ring,
    ) -> [f64; 3] {
        let body = |alone: bool| book.body(me, self.minute, alone);
        let (alone, joined) = (body(true), body(false));
        paired(self.fights.each_ref(), counted, |fights, counted| {
            let (alone, joined) = (alone.as_ref(), joined.as_ref());
            match counted {
                true => sum(fights, alone, joined, held, ring),
                false => 0.0,
            }
        })
    }
}
