//! A champion's sheet as abilities, lasting effects and rules over its stats.

mod again;
mod allies;
mod aura;
mod beside;
mod blows;
mod boost;
mod carried;
mod cast;
mod changed;
mod charge;
mod chosen;
mod control;
mod cooldown;
mod earned;
mod extends;
mod for_good;
mod heals;
mod hits;
mod hold;
mod kept;
mod keys;
mod leap;
mod low;
mod mechanics;
mod milestone;
mod odds;
mod passes_on;
mod passive;
mod permanent;
mod pierce;
mod price;
mod ramps;
mod rank;
mod refunds;
mod repeats;
mod shared;
mod shove;
mod slot;
mod swaps;
mod theft;
mod whom;

use combat::{Effect, Rule as Fight};
use gamedata::kit::{Kit, Slot, Trigger};

use crate::context::Ctx;
use crate::guess;
use crate::late::Late;
use crate::stats::{Bag, CritRule, Pace, Rule};
use crate::words;

pub(crate) use boost::{packet, shred, state};
pub(crate) use changed::into as changed;
pub(crate) use control::held;
pub(crate) use hits::{crits, lands, ticks};
pub(crate) use hold::{settle, Hold};
pub(crate) use keys::Key;
pub(crate) use mechanics::later;
pub(crate) use odds::settled;
pub(crate) use refunds::give_back;

pub(crate) struct Champion<'a> {
    pub abilities: Vec<Late<'a, combat::Ability>>,
    /// Those of them that are held to their most where that is worth it.
    pub holds: Vec<Hold<'a>>,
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
    let holds = keys.iter().enumerate().filter_map(|(place, &key)| Hold::new(ctx, kit, place, key)).collect();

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
            out.extend(refunds::rules(ctx, kit, &key));
            out.extend(for_good::effects(ctx, &key));
            out.extend(shared::more(ctx, &key, &way));
            out.extend(low::more(ctx, &key, &way));
            out.extend(earned::holds_back(ctx, kit, &key));
            out.extend(banked(ctx, &key));
            out
        }));
    }
    effects.push(Late::new(ctx, move |ctx| chosen::passive(ctx, kit)));
    for mechanic in &kit.mechanics {
        effects.push(Late::new(ctx, move |ctx| within(kit, mechanics::effects(ctx, kit, mechanic))));
    }
    // Nothing is gained by carrying what turned out to be empty.
    effects.retain(|made| !matches!(made, Late::Ready(made) if made.is_empty()));
    for what in kit.abilities.iter().flat_map(|a| a.unresolved.iter().map(move |u| (a.slot, u))) {
        use crate::left_out::{LeftOut, Why};
        ctx.note(|| LeftOut::new(format!("{:?}", what.0), &what.1.what, Why::Unresolved, 0.0));
    }

    odds::told(ctx, kit);

    let rules = permanent::rules(ctx, kit, &passive, &keys);
    let mut bag = permanent::drains(&passive);
    bag.add(gamedata::gear::GearStat::AttackRange, changed(ctx.who, kit).map_or(0.0, |now| now.attack_range));
    Champion {
        abilities,
        holds,
        slots,
        effects,
        rules,
        crit: permanent::crit(kit),
        pace: permanent::pace(ctx, kit),
        bag,
    }
}

/// The count that only this key's casts fill, when its uses are kept from the fights before.
fn banked(ctx: &Ctx, key: &Key) -> Option<Effect> {
    let counted = words::counted(&ctx.who.casts, &[Trigger::Cast(key.slot)]);
    let kept = key.sheet.banks && counted.abilities != 0;
    kept.then_some(Effect::Rule(Fight::ComesCounted { counted, already: guess::BANKED_USES }))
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
