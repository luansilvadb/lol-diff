//! Whom a piece touches, as the simulator aims.

use combat::{Ability, Aim, AllyPick};
use gamedata::gear::{Condition, On, Piece, Trigger};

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
            radius: piece.radius.or(piece.range).unwrap_or(guess::DASH),
            helped_within: piece.radius.filter(|_| piece.on == On::Allies),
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
            On::Area => vec![Aim::Enemy, Aim::Splash { targets: self.splashed }],
        }
    }

    /// The area its help covers, on what it does.
    pub fn spread(&self, out: &mut Ability) {
        out.width = out.width.max(self.helped_within.unwrap_or(0.0));
    }

    pub fn harms(&self) -> bool {
        matches!(self.on, On::Target | On::Splash | On::Around | On::Area)
    }
}
