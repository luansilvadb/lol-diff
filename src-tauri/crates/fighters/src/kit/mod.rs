//! A champion's sheet as abilities, lasting effects and rules over its stats.

mod aura;
mod beside;
mod blows;
mod boost;
mod cast;
mod changed;
mod charge;
mod control;
mod cooldown;
mod earned;
mod extends;
mod for_good;
mod hits;
mod kept;
mod keys;
mod leap;
mod low;
mod mechanics;
mod milestone;
mod passive;
mod permanent;
mod price;
mod rank;
mod refunds;
mod repeats;
mod shared;
mod slot;
mod whom;

use combat::Effect;
use gamedata::kit::{Kit, Slot};

use crate::context::Ctx;
use crate::late::Late;
use crate::stats::{Bag, CritRule, Pace, Rule};

pub(crate) use boost::{packet, shred, state};
pub(crate) use changed::into as changed;
pub(crate) use control::held;
pub(crate) use hits::{crits, lands, ticks};
pub(crate) use keys::Key;
pub(crate) use mechanics::later;
pub(crate) use refunds::give_back;

pub(crate) struct Champion<'a> {
    pub abilities: Vec<Late<'a, combat::Ability>>,
    /// The key each of them is on.
    pub slots: Vec<String>,
    pub effects: Vec<Late<'a, Vec<Effect>>>,
    pub rules: Vec<Rule<'a>>,
    pub crit: CritRule,
    pub pace: Option<Pace>,
    /// Flat extras.
    pub bag: Bag,
}

/// The keys a champion presses at these ranks.
pub(crate) fn keys<'a>(ctx: &Ctx, kit: &'a Kit) -> Vec<Key<'a>> {
    keys::split(ctx, kit).0
}

/// One key as the simulator casts it.
pub(crate) fn cast(ctx: &Ctx, kit: &Kit, key: &Key) -> combat::Ability {
    cast::ability(ctx, kit, key)
}

pub(crate) fn champion<'a>(ctx: &Ctx, kit: &'a Kit) -> Champion<'a> {
    let (keys, passive) = keys::split(ctx, kit);
    let abilities = keys.iter().map(|&key| Late::new(ctx, move |ctx| cast::ability(ctx, kit, &key))).collect();

    let slots = keys.iter().map(|key| format!("{:?}", key.slot)).collect();

    let mut effects = Vec::new();
    for &sheet in &passive {
        effects.push(Late::new(ctx, move |ctx| within(kit, passive::effects(ctx, kit, sheet))));
    }
    for &key in &keys {
        effects.push(Late::new(ctx, move |ctx| {
            let way = cast::way(ctx, kit, &key);
            let mut out = passive::half(ctx, kit, &key, &way);
            out.extend(aura::effect(ctx, &key, &way));
            out.extend(refunds::rules(ctx, &key));
            out.extend(for_good::effects(ctx, &key));
            out.extend(shared::more(ctx, &key, &way));
            out.extend(low::more(ctx, &key, &way));
            out.extend(earned::holds_back(ctx, kit, &key));
            out
        }));
    }
    for mechanic in &kit.mechanics {
        effects.push(Late::new(ctx, move |ctx| within(kit, mechanics::effects(ctx, kit, mechanic))));
    }
    // Nothing is gained by carrying what turned out to be empty.
    effects.retain(|made| !matches!(made, Late::Ready(made) if made.is_empty()));
    for what in kit.abilities.iter().flat_map(|a| a.unresolved.iter().map(move |u| (a.slot, u))) {
        use crate::left_out::{LeftOut, Why};
        ctx.note(|| LeftOut::new(format!("{:?}", what.0), &what.1.what, Why::Unresolved, 0.0));
    }

    let rules = permanent::rules(ctx, kit, &passive, &keys);
    let mut bag = permanent::drains(&passive);
    bag.add(gamedata::gear::GearStat::AttackRange, changed(ctx.who, kit).map_or(0.0, |now| now.attack_range));
    Champion { abilities, slots, effects, rules, crit: permanent::crit(kit), pace: permanent::pace(ctx, kit), bag }
}

fn within(kit: &Kit, effects: Vec<Effect>) -> Vec<Effect> {
    effects.into_iter().map(|effect| whom::within(kit, effect)).collect()
}

/// How long what a key leaves lasts, when its sheet tells.
fn slot_seconds(ctx: &Ctx, kit: &Kit, slot: Slot) -> Option<f64> {
    let sheet = kit.abilities.iter().find(|a| a.slot == slot && a.form.is_none())?;
    let key = Key { slot, index: 0, rank: ctx.who.rank(slot).max(1), sheet, main: true };
    cast::way(ctx, kit, &key).seconds
}
