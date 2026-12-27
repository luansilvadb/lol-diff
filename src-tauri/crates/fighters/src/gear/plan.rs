//! One sheet of gear, translated for one owner.

use combat::{Ability, Effect};
use gamedata::gear::{Effect as Does, GearStat, Growth, ItemSheet, Piece, RuneSheet, ShardSheet, SpellSheet, Trigger};
use gamedata::kit::{Hit, Unresolved};

use super::{always, hits, keep, shared, single, trigger};
use crate::context::Ctx;
use crate::formula::number;
use crate::late::Late;
use crate::left_out::{LeftOut, Why};
use crate::stats::Rule;

pub(crate) struct Plan<'a> {
    pub stats: Vec<(GearStat, f64)>,
    pub groups: Vec<Group<'a>>,
    pub growth: Vec<&'a Growth>,
    /// Energy each attack adds towards an Energized one.
    pub energy: f64,
    pub left_out: Vec<LeftOut>,
}

/// The pieces of one name, which work once however many items carry them.
pub(crate) struct Group<'a> {
    pub name: &'a str,
    /// Which of two copies is kept.
    pub strength: f64,
    /// Stat rules, each with the units of growth it waits for.
    pub rules: Vec<(Rule<'a>, Option<f64>)>,
    pub flat: Vec<(GearStat, f64)>,
    pub effects: Vec<Late<'a, Vec<Effect>>>,
    pub active: Option<Late<'a, Ability>>,
}

/// What the pieces hang on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Item,
    Rune,
}

pub(crate) fn item<'a>(ctx: &Ctx, sheet: &'a ItemSheet) -> Plan<'a> {
    let growth: Vec<&Growth> = sheet.growth.iter().map(|g| for_owner(g, ctx.who.ranged)).collect();
    let mut plan = pieces(ctx, &sheet.name, &sheet.pieces, Kind::Item);
    plan.stats = sheet.stats.iter().map(|(stat, amount)| (*stat, *amount)).collect();
    plan.growth = growth;
    unresolved(&mut plan, &sheet.name, &sheet.unresolved);
    plan
}

pub(crate) fn rune<'a>(ctx: &Ctx, sheet: &'a RuneSheet) -> Plan<'a> {
    let mut plan = pieces(ctx, &sheet.name, &sheet.pieces, Kind::Rune);
    plan.growth = sheet.growth.iter().map(|g| for_owner(g, ctx.who.ranged)).collect();
    unresolved(&mut plan, &sheet.name, &sheet.unresolved);
    plan
}

pub(crate) fn shard<'a>(ctx: &Ctx, sheet: &'a ShardSheet) -> Plan<'a> {
    pieces(ctx, &sheet.name, &sheet.pieces, Kind::Rune)
}

/// A summoner spell is one thing to press; `None` when it does nothing in a fight.
pub(crate) fn spell<'a>(ctx: &Ctx, sheet: &'a SpellSheet) -> Option<Late<'a, Ability>> {
    let pieces = sheet.pieces.iter().map(|piece| piece.for_owner(ctx.who.ranged));
    let pieces: Vec<&'a Piece> = pieces.filter(|piece| keep::known(ctx, piece)).collect();
    let (cooldown, range) = (sheet.cooldown, sheet.range);
    let charges = sheet.charges.as_ref();
    pieces.iter().for_each(|piece| shared::told(ctx, piece));
    let made = Late::new(ctx, move |ctx| {
        let mut out = trigger::pressed(ctx, &pieces);
        out.cooldown = charges.and_then(|c| c.recharge.first().copied()).unwrap_or(cooldown);
        out.charges = charges.map_or(0, |c| c.max);
        out.range = range.unwrap_or(out.range);
        out
    });
    let empty = matches!(&made, Late::Ready(made) if trigger::nothing(made));
    (!empty).then_some(made)
}

fn for_owner(growth: &Growth, ranged: bool) -> &Growth {
    match &growth.ranged {
        Some(other) if ranged => other,
        _ => growth,
    }
}

fn unresolved(plan: &mut Plan, from: &str, list: &[Unresolved]) {
    let left = |u: &Unresolved| LeftOut::new(from, format!("{}: {}", u.what, u.why), Why::Unresolved, 0.0);
    plan.left_out.extend(list.iter().map(left));
}

fn pieces<'a>(ctx: &Ctx, from: &str, pieces: &'a [Piece], kind: Kind) -> Plan<'a> {
    let mut names: Vec<&'a str> = Vec::new();
    for piece in pieces {
        if !names.contains(&piece.name.as_str()) {
            names.push(&piece.name);
        }
    }
    let outer = ctx.take_notes();
    let mut plan =
        Plan { stats: Vec::new(), groups: Vec::new(), growth: Vec::new(), energy: 0.0, left_out: Vec::new() };
    for name in names {
        let of_name: Vec<&'a Piece> = pieces
            .iter()
            .filter(|piece| piece.name == name)
            .map(|piece| piece.for_owner(ctx.who.ranged))
            .filter(|piece| keep::known(ctx, piece))
            .collect();
        plan.energy += of_name.iter().flat_map(|piece| &piece.effects).map(energy).sum::<f64>();
        plan.groups.push(group(ctx, name, of_name, kind));
    }
    plan.left_out = ctx.take_notes();
    for left in &mut plan.left_out {
        left.from = format!("{from}: {}", left.from);
    }
    for note in outer {
        ctx.note(|| note);
    }
    plan
}

fn energy(does: &Does) -> f64 {
    if let Does::Charge { energy } = does {
        *energy
    } else {
        0.0
    }
}

fn group<'a>(ctx: &Ctx, name: &'a str, pieces: Vec<&'a Piece>, kind: Kind) -> Group<'a> {
    let strength = pieces.iter().flat_map(|piece| &piece.effects).map(|does| strength(ctx, does)).sum();
    let mut out = Group { name, strength, rules: Vec::new(), flat: Vec::new(), effects: Vec::new(), active: None };
    let mut pressed = Vec::new();
    let mut set_off: Vec<&'a Piece> = Vec::new();
    for piece in pieces {
        shared::told(ctx, piece);
        keep::told_away(ctx, piece);
        match piece.trigger {
            Trigger::Always => always::piece(ctx, piece, &mut out),
            Trigger::Active if kind == Kind::Item => pressed.push(piece),
            _ => match hits::of_ally(ctx, piece) {
                Some(share) => always::off_ally(ctx, piece, share, &mut out),
                None => set_off.push(piece),
            },
        }
    }
    if !pressed.is_empty() {
        out.effects.extend(single::pressed(ctx, &pressed));
        let made = Late::new(ctx, move |ctx| trigger::pressed(ctx, &pressed));
        out.active = (!matches!(&made, Late::Ready(made) if trigger::nothing(made))).then_some(made);
    }
    out.flat.extend(set_off.iter().flat_map(|piece| single::flat(ctx, piece)));
    let made = Late::new(ctx, move |ctx| trigger::effects(ctx, &set_off));
    if !matches!(&made, Late::Ready(made) if made.is_empty()) {
        out.effects.push(made);
    }
    out
}

/// A rough size, to tell a Sheen from what it was built into.
fn strength(ctx: &Ctx, does: &Does) -> f64 {
    let size = |hit: &Hit| number(ctx, &hit.formula, 1) * hit.count;
    let strength = match does {
        Does::Hit(hit) | Does::Adaptive(hit) | Does::Shield { hit, .. } => size(hit),
        Does::Convert(convert) => number(ctx, &convert.amount, 1),
        Does::Grant(grant) => number(ctx, &grant.amount, 1),
        _ => 0.0,
    };
    ctx.take_asked();
    strength
}

impl<'a> Group<'a> {
    /// The stats it gives with this many units of growth.
    pub fn ready(&self, units: f64) -> impl Iterator<Item = Rule<'a>> + '_ {
        self.rules.iter().filter(move |(_, wanted)| wanted.is_none_or(|wanted| units >= wanted)).map(|(rule, _)| *rule)
    }
}
