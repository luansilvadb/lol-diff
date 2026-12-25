//! What each item is there for, told by the fights it was chosen by: the same order is weighed again
//! with the item emptied, with one part of it missing, and with one enemy less to use it on.

use coach::{appraise_match, Effort};
use gamedata::DamageType;

use super::answer::Plan;
use super::book::Book;
use super::question::{ItemQuestion, ItemSeat};
use super::shelf::is_finished;
use super::trial::{blank, parts, without, Part};
use crate::attributes::ItemNumbers;
use crate::{Db, TextKey};

/// An enemy is named when the item would be worth this much less without them.
const AGAINST: f64 = 0.15;
/// A part is named when this much of the item is lost with it.
const DOES_IT: f64 = 0.35;
/// Reasons of the usual kind speak of the enemy team as a whole.
const MOST: f64 = 0.6;

/// The reasons of each item, the one that weighs most first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Why(Vec<(u32, Vec<TextKey>)>);

impl Why {
    pub fn of(&self, id: u32) -> &[TextKey] {
        self.0.iter().find(|(item, _)| *item == id).map_or(&[], |(_, reasons)| reasons)
    }
}

/// An item at the end of the order that leads to it. What would come after is left out: it changes
/// little of what the item does, and it is most of the work.
struct Told {
    id: u32,
    order: Vec<u32>,
    parts: Vec<Part>,
}

impl Told {
    fn with(&self, other: u32) -> Vec<u32> {
        self.order.iter().map(|&id| if id == self.id { other } else { id }).collect()
    }
}

fn told(db: &Db, book: &Book, plan: &Plan) -> Vec<Told> {
    let sheet = |id: u32| book.sheets.items().find(|item| item.id == id);
    let in_order = |id: u32, order: &[u32]| {
        let place = order.iter().position(|&other| other == id && is_finished(db, id))?;
        Some(Told { id, order: order[..=place].to_vec(), parts: parts(sheet(id)?).collect() })
    };
    let own = plan.order.iter().filter_map(|&id| in_order(id, &plan.order));
    let others = plan.alternatives(db).into_iter().filter_map(|id| {
        in_order(id, plan.others.iter().find(|order| order.contains(&id))?)
    });
    own.chain(others).collect()
}

// How much each item loses without one of the enemies, as a share of what it gives.
fn against(
    book: &Book, question: &ItemQuestion, effort: &Effort, told: &[Told], gains: &[f64], enemy: usize,
) -> Option<Vec<f64>> {
    let mut less = question.clone();
    let seat = less.enemies.get_mut(enemy)?;
    *seat = ItemSeat { role: seat.role.clone(), ..ItemSeat::default() };
    let orders: Vec<Vec<u32>> = told.iter().flat_map(|item| [item.order.clone(), item.with(blank(item.id))]).collect();
    let trial = book.trial()?;
    let values = appraise_match(trial, &book.typical, &less.known(book), effort, &orders)?;
    let (pairs, _) = values.as_chunks::<2>();
    let left = pairs.iter().zip(gains).map(|([with, without], gain)| 1.0 - (with - without) / gain);
    Some(left.collect())
}

struct Team<'a> {
    db: &'a Db,
    physical: f64,
    heals: bool,
}

impl<'a> Team<'a> {
    fn of(db: &'a Db, question: &ItemQuestion) -> Self {
        let known = question.enemies.iter().filter_map(|seat| db.champion(seat.champion.as_deref()?));
        let (mut all, mut physical, mut heals) = (0.0, 0.0, false);
        for enemy in known {
            all += 1.0;
            physical += if enemy.damage_type == DamageType::Ad { 1.0 } else { 0.0 };
            heals |= crate::attributes::ChampionNumbers::ability_trait(enemy, "heal") >= 2.0;
        }
        Team { db, physical: if all > 0.0 { physical / all } else { 0.5 }, heals }
    }

    // What the part that does the work is, in words. The older texts say it better where they are true.
    fn part(&self, id: u32, part: Part) -> &'static str {
        let item = self.db.item(id);
        let gives = |stat: &str| item.is_some_and(|item| item.gives(stat));
        let does = |flag: &str| item.is_some_and(|item| item.flag(flag));
        match part {
            Part::Damage => "build.why.damage",
            Part::Health => "build.why.health",
            Part::Haste => "build.why.haste",
            Part::Resist if gives("armor") && !gives("mr") && self.physical >= MOST => "build.armor",
            Part::Resist if gives("mr") && !gives("armor") && self.physical <= 1.0 - MOST => "build.mr",
            Part::Resist => "build.why.resist",
            Part::Effect if does("grievous") && self.heals => "build.grievous",
            Part::Effect => "build.why.effect",
        }
    }
}

impl Plan {
    /// Finds out what each item of the order, and of those about as good, is there for.
    pub fn explained(self, db: &Db, book: &Book, effort: &Effort) -> Plan {
        let why = self.why(db, book, effort).unwrap_or_default();
        Plan { why, reasoned: true, ..self }
    }

    fn why(&self, db: &Db, book: &Book, effort: &Effort) -> Option<Why> {
        let question = ItemQuestion { previous: None, ..self.question.clone() };
        let told = told(db, book, self);
        let mut orders: Vec<Vec<u32>> = Vec::new();
        for item in &told {
            orders.push(item.order.clone());
            orders.push(item.with(blank(item.id)));
            orders.extend(item.parts.iter().map(|&part| item.with(without(item.id, part))));
        }
        let trial = book.trial()?;
        let values = appraise_match(trial, &book.typical, &question.known(book), effort, &orders)?;
        // Of each item: what it gives, and the part that most of it goes with.
        let mut left = values.as_slice();
        let mut gains = Vec::new();
        let mut parts = Vec::new();
        for item in &told {
            let (own, rest) = left.split_at_checked(2 + item.parts.len())?;
            left = rest;
            let gain = own[0] - own[1];
            gains.push(gain);
            let lost = item.parts.iter().zip(&own[2..]).map(|(&part, value)| (part, (own[0] - value) / gain));
            parts.push(lost.max_by(|a, b| a.1.total_cmp(&b.1)).filter(|&(_, share)| gain > 0.0 && share >= DOES_IT));
        }
        let mut best: Vec<Option<(&str, f64)>> = vec![None; told.len()];
        for (at, enemy) in question.enemies.iter().enumerate() {
            let Some(name) = enemy.champion.as_deref().filter(|id| db.champion(id).is_some()) else { continue };
            let lost = against(book, &question, effort, &told, &gains, at)?;
            for ((best, share), gain) in best.iter_mut().zip(lost).zip(&gains) {
                if *gain > 0.0 && share >= AGAINST && best.is_none_or(|(_, most)| share > most) {
                    *best = Some((name, share));
                }
            }
        }
        let team = Team::of(db, &question);
        let reasons = told.iter().zip(parts).zip(best).map(|((item, part), enemy)| {
            let part = part.map(|(part, _)| part);
            let holds = matches!(part, Some(Part::Health | Part::Resist));
            let key = if holds { "build.why.holds" } else { "build.why.against" };
            let named = enemy.map(|(name, _)| TextKey::with(key, [("enemy", name.into())]));
            let part = part.map(|part| TextKey::new(team.part(item.id, part)));
            (item.id, named.into_iter().chain(part).collect())
        });
        Some(Why(reasons.collect()))
    }
}
