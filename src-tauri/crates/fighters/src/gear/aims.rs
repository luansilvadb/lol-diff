//! Whom a piece touches, as the simulator aims.

use combat::{Ability, Aim, AllyPick, Shape};
use gamedata::gear::{Condition, On, Piece, Trigger};

use super::ground;
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;

/// Whom the effects of a piece land on, and for how long when they are lent.
#[derive(Clone, Debug)]
pub(super) struct How<'p> {
    pub name: &'p str,
    pub on: On,
    pub radius: f64,
    /// How far around it helps allies, where the game says.
    pub helped_within: Option<f64>,
    /// Radius of what may be left before it comes down.
    pub circle: Option<f64>,
    /// The longest anyone stays on the ground it covers.
    pub stay: f64,
    pub splashed: f64,
    pub pressed: bool,
    /// Attacks it takes turns with, for what is lent to them.
    pub attacks: Option<f64>,
    pub seconds: Option<f64>,
}

impl<'p> How<'p> {
    pub fn of(ctx: &Ctx, piece: &'p Piece) -> Self {
        // The first attack out of hiding is the one that opens the fight.
        let hidden = piece.conditions.iter().any(|when| matches!(when, Condition::Unseen(_)));
        let opening = piece.trigger == Trigger::OpeningAttack || hidden;
        let targets = piece.targets.as_ref().map(|targets| number(ctx, targets, 1));
        Self {
            name: &piece.name,
            on: piece.on,
            radius: ground::radius(ctx, piece).or(piece.range).unwrap_or(guess::DASH),
            helped_within: ground::radius(ctx, piece).filter(|_| piece.on == On::Allies),
            circle: ground::circle(ctx, piece),
            stay: ground::stay(ctx, piece, 0.0).unwrap_or(f64::INFINITY),
            splashed: targets.unwrap_or(guess::SPLASHED),
            pressed: piece.trigger == Trigger::Active,
            attacks: opening.then_some(1.0),
            // What holds while an enemy is held lasts about as long as that.
            seconds: matches!(piece.trigger, Trigger::Impair | Trigger::Immobilize).then_some(guess::LASTING_SECONDS),
        }
    }

    /// Everyone the piece lands on, one aim for each kind.
    pub fn aims(&self, ctx: &Ctx, pick: AllyPick) -> Vec<Aim> {
        let alone = ctx.who.alone;
        match self.on {
            On::Target => vec![Aim::Enemy],
            On::Owner => vec![Aim::Caster],
            // Something pressed for an ally can be used on oneself.
            On::Ally if alone && self.pressed => vec![Aim::Caster],
            On::Ally if alone => Vec::new(),
            On::Ally if self.pressed && pick == AllyPick::Neediest => vec![Aim::Ally(AllyPick::NeediestOrCaster)],
            On::Ally => vec![Aim::Ally(pick)],
            On::OwnerAndAlly | On::Allies if alone => vec![Aim::Caster],
            On::OwnerAndAlly => vec![Aim::Caster, Aim::Ally(pick)],
            On::Allies => vec![Aim::Ally(AllyPick::All)],
            On::Splash => vec![Aim::Splash { targets: self.splashed }],
            On::Around => vec![Aim::Around { radius: self.radius }],
            // Each one of those in it walks out or does not: the area counts them all.
            On::Area if self.circle.is_some() => vec![Aim::Enemy],
            On::Area => vec![Aim::Enemy, Aim::Splash { targets: self.splashed }],
        }
    }

    /// The area it covers, on what it does.
    pub fn spread(&self, out: &mut Ability) {
        let held = !out.controls.is_empty() || !out.slows.is_empty();
        if self.circle.is_some() {
            out.shape = Shape::Area { targets: 1.0 + self.splashed };
        } else if self.on == On::Around && held && out.lands_after > 0.0 {
            // Damage around the owner looks for who is near by itself; what holds them does not.
            out.range = out.range.min(self.radius);
            out.width = out.width.max(self.radius);
        }
        out.width = out.width.max(self.helped_within.or(self.circle).unwrap_or(0.0));
    }

    pub fn harms(&self) -> bool {
        matches!(self.on, On::Target | On::Splash | On::Around | On::Area)
    }
}
