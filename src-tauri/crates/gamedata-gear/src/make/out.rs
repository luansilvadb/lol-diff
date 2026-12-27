//! What the recipes of one sheet fill in.

use gamedata::gear::{Condition, Effect, Growth, On, Piece, Shared, Trigger, Utility, UtilityKind};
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

    /// Everything another sheet's worth of effects holds, after what is here.
    pub fn append(&mut self, mut other: Self) {
        self.pieces.append(&mut other.pieces);
        self.growth.append(&mut other.growth);
        self.utility.append(&mut other.utility);
        self.unresolved.append(&mut other.unresolved);
        self.review.append(&mut other.review);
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

/// Why a review is due where a buff lent to allies is taken not to add up.
pub const ONE_BUFF: &str = "two owners' are taken as one buff started over, which no text says";

pub trait PieceExt {
    fn cooldown(&mut self, seconds: Formula) -> &mut Self;
    fn cooldown_each(&mut self, seconds: Formula) -> &mut Self;
    fn when(&mut self, condition: Condition) -> &mut Self;
    fn radius(&mut self, units: f64) -> &mut Self;
    fn max_radius(&mut self, units: f64) -> &mut Self;
    fn range(&mut self, units: f64) -> &mut Self;
    fn active(&mut self) -> &mut Self;
    /// Nothing of it happens to an owner who fights alone.
    fn with_ally(&mut self) -> &mut Self;
    /// What a second owner's copy leaves on a unit within `seconds` of the first.
    fn less_after(&mut self, seconds: f64, share: f64) -> &mut Self;
    /// A second owner's copy does nothing to a unit that has the first one's.
    fn one_at_a_time(&mut self) -> &mut Self;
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

    fn max_radius(&mut self, units: f64) -> &mut Self {
        self.max_radius = Some(units);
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

    fn with_ally(&mut self) -> &mut Self {
        self.with_ally = true;
        self
    }

    fn less_after(&mut self, seconds: f64, share: f64) -> &mut Self {
        self.shared = Some(Shared { seconds: Some(seconds), share });
        self
    }

    fn one_at_a_time(&mut self) -> &mut Self {
        self.shared = Some(Shared { seconds: None, share: 0.0 });
        self
    }
}
