//! The kinds of effect an item or a rune has, read off its sheet: nobody is named.

use gamedata::gear::{Effect, GearStat, ItemSheet, On, Piece, RuneSheet, Trigger};
use gamedata::kit::{HitKind, StateKind, Timing};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// Heals, shields or strengthens allies.
    Allies,
    /// Damage to more than one enemy.
    Area,
    /// The first attack after an ability hits harder.
    Spellblade,
    SpellShield,
    /// The player presses it.
    Active,
    /// Damage by the second.
    BySecond,
    /// Any other effect of an attack that lands.
    OnHit,
    /// None of these: numbers, and what is always there.
    Plain,
}

pub const KINDS: usize = 8;

impl Kind {
    pub const ALL: [Kind; KINDS] = [
        Kind::Allies,
        Kind::Area,
        Kind::Spellblade,
        Kind::SpellShield,
        Kind::Active,
        Kind::BySecond,
        Kind::OnHit,
        Kind::Plain,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Allies => "aid for allies",
            Kind::Area => "area damage",
            Kind::Spellblade => "spellblade",
            Kind::SpellShield => "spell shield",
            Kind::Active => "active",
            Kind::BySecond => "damage by the second",
            Kind::OnHit => "on hit",
            Kind::Plain => "plain numbers",
        }
    }
}

/// `test` of an effect or of any it brings later.
fn any(effect: &Effect, test: &dyn Fn(&Effect) -> bool) -> bool {
    let inside = match effect {
        Effect::Lasting { effects, .. }
        | Effect::ForEachHit { effects, .. }
        | Effect::Delayed { effects, .. }
        | Effect::ForAttacks { effects, .. } => effects.as_slice(),
        _ => &[],
    };
    test(effect) || inside.iter().any(|one| any(one, test))
}

fn hurts(effect: &Effect) -> bool {
    let kind = match effect {
        Effect::Hit(hit) | Effect::Adaptive(hit) => &hit.kind,
        _ => return false,
    };
    !matches!(kind, HitKind::Heal | HitKind::Shield)
}

fn lasts(effect: &Effect) -> bool {
    let hit = match effect {
        Effect::Hit(hit) | Effect::Adaptive(hit) => hit,
        _ => return false,
    };
    hurts(effect) && matches!(hit.timing, Timing::Over(_) | Timing::Every { .. })
}

fn shields(effect: &Effect) -> bool {
    matches!(effect, Effect::State(state) if state.kind == StateKind::SpellShield)
}

fn is(piece: &Piece, kind: Kind) -> bool {
    let has = |test: &dyn Fn(&Effect) -> bool| piece.effects.iter().any(|one| any(one, test));
    match kind {
        Kind::Allies => {
            let on = matches!(piece.on, On::Ally | On::OwnerAndAlly | On::Allies);
            on || piece.trigger == Trigger::Support
        }
        Kind::Area => matches!(piece.on, On::Splash | On::Around | On::Area) && has(&hurts),
        Kind::Spellblade => matches!(piece.trigger, Trigger::AttackAfterCast { .. }),
        Kind::SpellShield => has(&shields),
        Kind::Active => piece.active,
        Kind::BySecond => has(&lasts),
        Kind::OnHit => {
            let attack = matches!(
                piece.trigger,
                Trigger::Attack | Trigger::NthAttack { .. } | Trigger::Energized
            );
            attack && piece.on == On::Target && has(&hurts)
        }
        Kind::Plain => false,
    }
}

fn of(pieces: &[Piece], aids: bool) -> Vec<Kind> {
    let has = |kind: Kind| pieces.iter().any(|piece| is(piece, kind));
    let mut all: Vec<Kind> = Kind::ALL.into_iter().filter(|&kind| has(kind)).collect();
    if aids && !all.contains(&Kind::Allies) {
        all.insert(0, Kind::Allies);
    }
    if all.is_empty() {
        all.push(Kind::Plain);
    }
    all
}

pub fn of_item(sheet: &ItemSheet) -> Vec<Kind> {
    of(
        &sheet.pieces,
        sheet.stats.contains_key(&GearStat::HealShieldPower),
    )
}

pub fn of_rune(sheet: &RuneSheet) -> Vec<Kind> {
    of(&sheet.pieces, false)
}
