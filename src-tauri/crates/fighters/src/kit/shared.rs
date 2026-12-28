//! States of an enemy that are there for the whole team: a control anyone put, a poison, a mark that
//! friends finish. The sheet names them among what an ability gives to everyone, or as what a hit
//! counts.

use combat::{Condition, Counted, Effect, Event, Hitters, PacketEffect, Tag};
use gamedata::kit::{Ability, Factor, Hit, Kit, Whom};

use super::{boost, hits, whom, Key};
use crate::context::Ctx;
use crate::guess;

fn named(state: &str) -> Option<Tag> {
    match state {
        "Airborne" => Some(Tag::Airborne),
        "Immobilized" => Some(Tag::Immobilized),
        "Poisoned" => Some(Tag::Poisoned),
        _ => None,
    }
}

/// Those a key has to leave. A control is seen on whoever is held, with nothing to write.
fn is_left(tag: &Tag) -> bool {
    *tag == Tag::Poisoned
}

fn tags(sheet: &Ability) -> impl Iterator<Item = Tag> + '_ {
    sheet.helps.iter().filter(|help| help.whom == Whom::Team).filter_map(|help| named(&help.what))
}

/// The state an enemy has to be in for the ability to be of any use on it.
pub(super) fn needed(sheet: &Ability) -> Option<Tag> {
    tags(sheet).find(|tag| !is_left(tag))
}

pub(super) fn mark(tag: Tag, seconds: f64) -> combat::Packet {
    boost::packet(PacketEffect::Tag { tag, seconds }, combat::Formula::default(), combat::Aim::Enemy)
}

/// What the key leaves on whom it lands, for as long as the rest of what it does to them.
pub(super) fn leave(sheet: &Ability, out: &mut combat::Ability) {
    let burns = out.packets.iter().filter_map(|packet| match packet.delivery {
        combat::Delivery::OverTime { seconds } => Some(seconds),
        _ => None,
    });
    let lasts = burns.chain(out.slows.iter().map(|slow| slow.seconds)).reduce(f64::max);
    let left = tags(sheet).filter(is_left).map(|tag| mark(tag, lasts.unwrap_or(guess::MARK_SECONDS)));
    out.packets.extend(left.collect::<Vec<_>>());
}

/// The same of a passive, whose attacks leave it.
pub(super) fn by_attacks(sheet: &Ability) -> Vec<Effect> {
    let left = tags(sheet).filter(is_left).map(|tag| mark(tag, guess::MARK_SECONDS)).collect();
    hits::whenever(Event::Counted(Counted::ATTACKS), 0.0, left).into_iter().collect()
}

/// The state a hit counts, and the hit as it is on somebody in that state.
fn counted(hit: &Hit) -> Option<(Tag, Hit)> {
    let tag_of = |factor: &Factor| match factor {
        Factor::Stacks(name) => named(name),
        _ => None,
    };
    let tag = hit.formula.terms.iter().flat_map(|term| &term.factors).find_map(tag_of)?;
    let mut there = hit.clone();
    there.formula.terms.iter_mut().for_each(|term| term.factors.retain(|factor| tag_of(factor).is_none()));
    Some((tag, there))
}

/// Whether the hit is only for somebody in one of these states: see [`more`].
pub(super) fn waits(hit: &Hit) -> bool {
    counted(hit).is_some()
}

/// What the key does beside the rest to whoever is in the state it looks for.
pub(super) fn more(ctx: &Ctx, key: &Key, way: &hits::Way) -> Vec<Effect> {
    let on = Event::Counted(Counted::ability(usize::from(key.index)));
    let there = key.sheet.hits.iter().filter_map(counted);
    let effect = |(tag, hit): (Tag, Hit)| {
        let does = combat::Ability {
            packets: vec![hits::packet(ctx, &hit, way, 1.0)],
            range: guess::FAR,
            ..Default::default()
        };
        Effect::Triggered { on, when: vec![Condition::Tagged { tag }], does: Box::new(does) }
    };
    there.map(effect).collect()
}

/// A number for the mark of that name, the same for whoever leaves it and whoever reads it.
pub(super) fn numbered(name: &str) -> Tag {
    Tag::Mark(name.bytes().fold(2_166_136_261, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(16_777_619)))
}

/// A count that the champion starts on an enemy and that the attacks of the whole team go on with,
/// when what it sets off is said to be everyone's. `every` is the whole of it, `rest` how long the
/// enemy is left alone after.
pub(super) fn team_count(
    ctx: &Ctx,
    kit: &Kit,
    dealt: &[Hit],
    (counted, every, rest): (Counted, u8, f64),
    does: combat::Ability,
) -> Option<Vec<Effect>> {
    let everyones = dealt.iter().find(|hit| whom::of(kit, None, &hit.source) == Whom::Team)?;
    if ctx.who.alone || every < 2 {
        return None;
    }
    let tag = numbered(&everyones.source);
    let left = hits::whenever(Event::Counted(counted), 0.0, vec![mark(tag, guess::MARK_SECONDS)]);
    // The hit that leaves the mark is the first of them.
    let on = Event::Nth { counted: Counted::ATTACKS, by: Hitters::Team, every: every - 1, within: 0.0, rest };
    let done = Effect::Triggered { on, when: vec![Condition::Tagged { tag }], does: Box::new(does) };
    Some(left.into_iter().chain([done]).collect())
}
