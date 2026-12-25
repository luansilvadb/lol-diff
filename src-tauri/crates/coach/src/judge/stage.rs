//! Everyone on the field at one minute of the match, and the fights of each scene.

use std::collections::BTreeMap;
use std::sync::atomic::AtomicUsize;

use advisor::{Held, Scene};
use combat::Fighter;

use super::field::Field;
use super::fight::{Fight, Simulator};
use super::hunt::hunt;
use super::MatchJudge;
use crate::book::{Body, Book};
use crate::future::Actor;

pub(crate) struct Stage<'s> {
    minute: f64,
    alone: Option<Body<'s>>,
    joined: Option<Body<'s>>,
    /// By `Scene::index`.
    pub fights: [Vec<Fight>; 3],
    /// How likely each person is to get to me, by their place in the party.
    pub reach: BTreeMap<usize, f64>,
}

fn sum(fights: &[Fight], me: &Fighter, simulator: Simulator, refused: &AtomicUsize) -> f64 {
    let margins = fights
        .iter()
        .map(|f| f.share * f.margin(me, simulator, refused));
    margins.sum()
}

impl<'s> Stage<'s> {
    pub(super) fn new(judge: &MatchJudge<'s>, minute: f64, simulator: Simulator) -> Stage<'s> {
        let field = Field { judge, minute };
        let (book, me) = (judge.book, &judge.me);
        let alone = book.body(me, minute, true);
        let mut fights = [
            field.fights(combat::Scene::Lane, field.lane()),
            Vec::new(),
            field.fights(combat::Scene::TeamFight, field.teams()),
        ];
        let mut reach = BTreeMap::new();
        if let Some(alone) = &alone {
            let usual = alone.with(&me.held_at(book, minute));
            let hunt = hunt(&field, &usual, simulator);
            fights[Scene::Encounter.index()] = field.fights(combat::Scene::Encounter, hunt.sides);
            reach = hunt.reach;
        }
        Stage {
            minute,
            alone,
            joined: book.body(me, minute, false),
            fights,
            reach,
        }
    }

    /// All the fights of a scene are of one kind: alone, or in company.
    fn is_alone(&self, scene: Scene) -> bool {
        let first = self.fights[scene.index()].first();
        first.is_some_and(Fight::alone)
    }

    pub(super) fn margin(
        &self,
        held: &Held,
        scene: Scene,
        simulator: Simulator,
        refused: &AtomicUsize,
    ) -> f64 {
        let body = if self.is_alone(scene) {
            &self.alone
        } else {
            &self.joined
        };
        let me = body.as_ref().map(|body| body.with(held));
        me.map_or(0.0, |me| {
            sum(&self.fights[scene.index()], &me, simulator, refused)
        })
    }

    /// The margin for me with other runes or other spells. The enemies of the encounter stay the
    /// same.
    pub fn margin_as(
        &self,
        me: &Actor,
        book: &Book,
        held: &Held,
        scene: Scene,
        simulator: Simulator,
    ) -> f64 {
        let me = book.body(me, self.minute, self.is_alone(scene));
        let me = me.map(|body| body.with(held));
        let ignored = AtomicUsize::new(0);
        me.map_or(0.0, |me| {
            sum(&self.fights[scene.index()], &me, simulator, &ignored)
        })
    }
}
