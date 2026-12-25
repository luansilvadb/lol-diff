//! Everyone on the field at one minute of the match, and the fights of each scene.

use std::sync::atomic::AtomicUsize;

use advisor::{Held, Scene};
use combat::Fighter;

use super::field::Field;
use super::fight::{Fight, Simulator};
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
    (simulator, refused): (Simulator, &AtomicUsize),
) -> f64 {
    let ready = |body: Option<&Body>, wanted: bool| -> Option<Fighter> {
        let any = fights.iter().any(|fight| fight.alone() == wanted);
        body.filter(|_| any).map(|body| body.with(held))
    };
    let (alone, joined) = (ready(alone, true), ready(joined, false));
    let margins = fights.iter().filter_map(|fight| {
        let me = if fight.alone() { &alone } else { &joined };
        Some(fight.share * fight.margin(me.as_ref()?, simulator, refused))
    });
    margins.sum()
}

impl<'s> Stage<'s> {
    pub(super) fn new(judge: &MatchJudge<'s>, minute: f64, simulator: Simulator) -> Stage<'s> {
        let field = Field { judge, minute };
        let (book, me) = (judge.book, &judge.me);
        let alone = book.body(me, minute, true);
        let usual = alone
            .as_ref()
            .map(|body| body.with(&me.held_at(book, minute)));
        let encounters = usual.map(|usual| field.encounters(&usual, simulator));
        Stage {
            minute,
            alone,
            joined: book.body(me, minute, false),
            fights: [field.lane(), encounters.unwrap_or_default(), field.teams()],
        }
    }

    pub(super) fn margin(
        &self,
        held: &Held,
        scene: Scene,
        simulator: Simulator,
        refused: &AtomicUsize,
    ) -> f64 {
        let (alone, joined) = (self.alone.as_ref(), self.joined.as_ref());
        let fights = &self.fights[scene.index()];
        sum(fights, alone, joined, held, (simulator, refused))
    }

    /// The margin of each scene in `counted`, for me with other runes, spells or ranks. Whoever is
    /// in the fights stays the same.
    pub fn margins_as(
        &self,
        me: &Actor,
        book: &Book,
        held: &Held,
        counted: [bool; 3],
        simulator: Simulator,
    ) -> [f64; 3] {
        let body = |alone: bool| book.body(me, self.minute, alone);
        let ignored = AtomicUsize::new(0);
        let (alone, joined) = (body(true), body(false));
        std::array::from_fn(|scene| {
            let fights = &self.fights[scene];
            let (alone, joined) = (alone.as_ref(), joined.as_ref());
            match counted[scene] {
                true => sum(fights, alone, joined, held, (simulator, &ignored)),
                false => 0.0,
            }
        })
    }
}
