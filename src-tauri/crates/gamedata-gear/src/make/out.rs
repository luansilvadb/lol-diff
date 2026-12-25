//! What the recipes of one sheet fill in.

use gamedata::gear::{Condition, Effect, Growth, On, Piece, Trigger, Utility, UtilityKind};
use gamedata::kit::{Formula, Unresolved};

#[derive(Debug, Default)]
pub struct Out {
    pub pieces: Vec<Piece>,
    pub growth: Vec<Growth>,
    pub utility: Vec<Utility>,
    pub unresolved: Vec<Unresolved>,
    pub review: Vec<String>,
}

impl Out {
    /// A new piece, to be filled by the returned reference.
    pub fn piece(&mut self, name: &str, trigger: Trigger, on: On, effects: Vec<Effect>) -> &mut Piece {
        self.pieces.push(Piece { name: name.to_string(), trigger, on, effects, ..Piece::default() });
        let last = self.pieces.len() - 1;
        &mut self.pieces[last]
    }

    pub fn utility(&mut self, kind: UtilityKind, name: &str, amount: Option<Formula>) {
        self.utility.push(Utility { kind, name: name.to_string(), amount, ranged: None });
    }

    pub fn unresolved(&mut self, what: &str, why: &str) {
        self.unresolved.push(Unresolved { what: what.to_string(), why: why.to_string() });
    }

    pub fn review(&mut self, why: impl Into<String>) {
        // A recipe that runs for two headings of one name would say it twice.
        let why = why.into();
        if !self.review.contains(&why) {
            self.review.push(why);
        }
    }
}

pub trait PieceExt {
    fn cooldown(&mut self, seconds: Formula) -> &mut Self;
    fn cooldown_each(&mut self, seconds: Formula) -> &mut Self;
    fn when(&mut self, condition: Condition) -> &mut Self;
    fn radius(&mut self, units: f64) -> &mut Self;
    fn range(&mut self, units: f64) -> &mut Self;
    fn active(&mut self) -> &mut Self;
}

impl PieceExt for Piece {
    fn cooldown(&mut self, seconds: Formula) -> &mut Self {
        self.cooldown = Some(seconds);
        self
    }

    fn cooldown_each(&mut self, seconds: Formula) -> &mut Self {
        self.per_target = true;
        self.cooldown(seconds)
    }

    fn when(&mut self, condition: Condition) -> &mut Self {
        self.conditions.push(condition);
        self
    }

    fn radius(&mut self, units: f64) -> &mut Self {
        self.radius = Some(units);
        self
    }

    fn range(&mut self, units: f64) -> &mut Self {
        self.range = Some(units);
        self
    }

    fn active(&mut self) -> &mut Self {
        self.active = true;
        self
    }
}
