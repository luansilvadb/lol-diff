//! Which of the five enemies it was who caught somebody alone, held against how the model says
//! the duel with each of them would go: what `judge::threat` goes by.

use advisor::Scene;
use combat::{simulate, Fighter};
use fighters::Sheets;

use super::super::people::actor;
use super::super::Played;
use super::fights::fights;
use super::seats;
use crate::book::Book;
use crate::typical::Typical;

/// Somebody caught alone: how each of the five enemies fares against them, and who it was.
pub struct Caught {
    pub margins: [f64; 5],
    pub by: usize,
}

pub fn caught(sheets: &Sheets, typical: &Typical, all: &[Played]) -> Vec<Caught> {
    let book = Book::new(sheets, typical);
    let mut out = Vec::new();
    for played in all {
        let Some(seats) = seats(&book, played) else {
            continue;
        };
        let body = |at: usize, minute: f64| -> Option<Fighter> {
            let actor = actor(&book, played, &played.players[at], seats.lanes[at], minute);
            let held = actor.held_at(&book, minute);
            Some(book.body(&actor, minute, true)?.with(&held))
        };
        for fight in fights(&played.kills, &seats) {
            let first = fight.people.first().zip(fight.deaths.first());
            let Some((&killer, &(minute, victim))) = first else {
                continue;
            };
            let side = seats.side[victim];
            if fight.sizes[side] > 1 || fight.scene(&seats.lanes) != Scene::Encounter {
                continue;
            }
            let enemies: Vec<usize> = (0..10).filter(|&at| seats.side[at] != side).collect();
            let margin = |&at: &usize| -> Option<f64> {
                let (me, enemy) = (body(victim, minute)?, body(at, minute)?);
                let fought = simulate(combat::Scene::Encounter, &[me], &[enemy]);
                fought.ok().map(|outcome| outcome.margin)
            };
            let margins: Option<Vec<f64>> = enemies.iter().map(margin).collect();
            let margins = margins.and_then(|all| <[f64; 5]>::try_from(all).ok());
            let by = enemies.iter().position(|&at| at == killer);
            out.extend(margins.zip(by).map(|(margins, by)| Caught { margins, by }));
        }
    }
    out
}

/// How likely what happened was, by the mean logarithm of the chance given to whoever it was, when
/// an enemy that beats me by `seconds` more is e times as likely. Knowing nothing gives -1.609.
pub fn likelihood(all: &[Caught], seconds: f64) -> f64 {
    let one = |caught: &Caught| {
        let weights = caught.margins.map(|margin| (-margin / seconds).exp());
        (weights[caught.by] / weights.iter().sum::<f64>()).ln()
    };
    all.iter().map(one).sum::<f64>() / all.len().max(1) as f64
}
