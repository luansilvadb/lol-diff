//! What an ability's numbers put on a health bar.

use combat::{Aim, AllyPick, Delivery, Effect, Event, Formula, Packet, PacketEffect, Strike, Term};
use gamedata::kit::{Factor, Hit, HitKind, Kit, Slot, Stat, Timing, When};

use super::{rank, whom};
use crate::context::Ctx;
use crate::formula::{lower, number, scaled, sum};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::words;

/// How the hits of one ability reach their target when they do not say it themselves.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Way {
    pub rank: u8,
    /// How long what the ability leaves lasts, when the sheet tells.
    pub seconds: Option<f64>,
    /// The same of what it gives, the time its empowered attacks wait to be made left out.
    pub given: Option<f64>,
    /// Attacks it changes.
    pub attacks: Option<f64>,
    /// Stacks an ability that counts them finds.
    pub stacks: f64,
}

/// The hits an ordinary use counts, each with the share of it that does. Where the sheet has only
/// the best case of the damage, part of that stands for the ordinary one.
pub(crate) fn counting<'a>(ctx: &Ctx, from: &str, hits: &'a [Hit], rank: u8) -> Vec<(&'a Hit, f64)> {
    let mut out: Vec<(&Hit, f64)> = Vec::with_capacity(hits.len());
    for hit in hits {
        let ordinary = |other: &Hit| other.when == When::Always && same_side(other.kind, hit.kind);
        match hit.when {
            When::Always => out.push((hit, 1.0)),
            When::WithAlly if !ctx.who.alone => out.push((hit, 1.0)),
            When::PerExtra if !ctx.who.alone => out.push((hit, guess::AREA_TARGETS - 1.0)),
            When::AtBest if !hits.iter().any(ordinary) => {
                ctx.note(|| LeftOut::new(from, &hit.source, Why::BestCase, size(ctx, hit, rank)));
                out.push((hit, guess::AT_BEST));
            }
            // `low` gives it to those below the line.
            When::IfCondition if hit.below.is_some() => {}
            When::IfCondition | When::WithAlly => {
                ctx.note(|| LeftOut::new(from, &hit.source, Why::Conditional, size(ctx, hit, rank)));
            }
            When::AtBest | When::Total | When::PerExtra => {}
        }
    }
    out
}

fn same_side(one: HitKind, other: HitKind) -> bool {
    words::damage(one).is_some() == words::damage(other).is_some()
}

/// About how much it is, for the list of what was left out.
fn size(ctx: &Ctx, hit: &Hit, rank: u8) -> f64 {
    // Asking for the stats here must not make the whole ability wait for them.
    let asked = ctx.take_asked();
    let size = number(ctx, &hit.formula, rank::of_hit(ctx.who, hit, rank)) * hit.count;
    ctx.take_asked();
    if asked {
        ctx.ask();
    }
    size
}

/// Critical strikes multiply it, and the formula does not already say so.
pub(crate) fn crits(hit: &Hit) -> bool {
    let reads =
        |factor: &Factor| matches!(factor, Factor::Stat(of) if matches!(of.stat, Stat::CritChance | Stat::CritDamage));
    hit.crit && !hit.formula.terms.iter().any(|term| term.factors.iter().any(reads))
}

/// One target's worth of the hit, less the plain attack where it takes that one's place.
pub(crate) fn amount(ctx: &Ctx, hit: &Hit, rank: u8) -> Formula {
    let whole = scaled(lower(ctx, &hit.formula, rank::of_hit(ctx.who, hit, rank)), hit.count);
    if !hit.replaces_attack {
        return whole;
    }
    let attack = |coef: f64, times| Term {
        coef,
        stat: combat::Stat::AttackDamage,
        scope: combat::Scope::Total,
        target: false,
        times,
    };
    let mut plain = Formula { terms: vec![attack(-1.0, None)], ..Formula::default() };
    if !crits(hit) {
        // The average critical part of the attack it replaces goes too.
        let extra = ctx.stats().crit_damage - 1.0;
        let chance = (combat::Stat::CritChance, combat::Scope::Total, false);
        plain.terms.push(attack(-extra, Some(chance)));
    }
    sum(whole, plain)
}

/// The hit as part of an ability, `share` of it; what heals or shields is the champion's until
/// `whom` says who gets it.
pub(crate) fn packet(ctx: &Ctx, hit: &Hit, way: &Way, share: f64) -> Packet {
    let amount = amount(ctx, hit, way.rank);
    let (delivery, times) = match &hit.timing {
        Timing::Instant => (Delivery::Instant, 1.0),
        Timing::PerStack => (Delivery::Instant, way.stacks),
        Timing::NextAttack => {
            // The count says how many times it lands in all, which the attacks share.
            let attacks = way.attacks.unwrap_or(hit.count).max(1.0);
            (Delivery::NextAttacks { attacks }, 1.0 / attacks)
        }
        Timing::PerAttack => match way.attacks {
            Some(attacks) if hit.replaces_attack => (Delivery::NextAttacks { attacks }, 1.0),
            _ => {
                let seconds = way.given.or(way.seconds).unwrap_or(guess::LASTING_SECONDS);
                (Delivery::OnAttacks { seconds }, 1.0)
            }
        },
        Timing::Over(over) => (Delivery::OverTime { seconds: number(ctx, over, way.rank).max(0.25) }, 1.0),
        Timing::Every { interval, seconds } => {
            let given = seconds.as_ref().map(|seconds| number(ctx, seconds, way.rank));
            // Past any fight it means "until stopped".
            let given = given.filter(|seconds| *seconds < guess::WHOLE_FIGHT);
            let seconds = given.or(way.seconds).unwrap_or(guess::TOGGLE_SECONDS);
            (Delivery::OverTime { seconds }, ticks(seconds, *interval))
        }
    };
    let (effect, aim) = lands(hit, false);
    // Its own time, or else that of what the key leaves.
    let stands = hit.seconds.as_ref().map(|given| number(ctx, given, rank::of_hit(ctx.who, hit, way.rank)));
    let effect = match (effect, stands.or(way.seconds)) {
        (PacketEffect::Shield { magic_only, .. }, Some(seconds)) => PacketEffect::Shield { seconds, magic_only },
        (effect, _) => effect,
    };
    Packet { effect, amount: scaled(amount, times * share), delivery, aim, crit: crits(hit) }
}

/// Times something that lands every `interval` does so in `seconds`; a last part of one does not.
pub(crate) fn ticks(seconds: f64, interval: f64) -> f64 {
    (seconds / interval.max(0.1) + 0.001).floor().max(1.0)
}

/// What the hit is and whom it is for.
pub(crate) fn lands(hit: &Hit, ally: bool) -> (PacketEffect, Aim) {
    let friend = if ally { Aim::Ally(AllyPick::Neediest) } else { Aim::Caster };
    match words::damage(hit.kind) {
        Some(kind) => (PacketEffect::Damage(kind), Aim::Enemy),
        None if hit.kind == HitKind::Heal => (PacketEffect::Heal, friend),
        None => (PacketEffect::Shield { seconds: guess::SHIELD_SECONDS, magic_only: hit.magic_only }, friend),
    }
}

/// How many times over the amount lands, for what an effect deals in one go.
fn repeats(ctx: &Ctx, hit: &Hit, rank: u8) -> f64 {
    match &hit.timing {
        Timing::Every { interval, seconds: Some(seconds) } => ticks(number(ctx, seconds, rank), *interval),
        _ => 1.0,
    }
}

/// The damaging ones of `hits`, as an effect deals them.
pub(crate) fn strikes(ctx: &Ctx, hits: &[Hit], rank: u8, share: f64) -> Vec<Strike> {
    let ordinary = |hit: &&Hit| hit.when != When::Total && (hit.when != When::WithAlly || !ctx.who.alone);
    hits.iter()
        .filter(ordinary)
        .filter_map(|hit| {
            let kind = words::damage(hit.kind)?;
            let least = if matches!(hit.when, When::Always | When::WithAlly) { 1.0 } else { guess::AT_BEST };
            let damage = scaled(amount(ctx, hit, rank), repeats(ctx, hit, rank) * share * least);
            Some(Strike { kind, damage, crit: crits(hit) })
        })
        .collect()
}

/// The heals and shields of `hits`, for an effect to give on an event of its own; those of a
/// mechanic have no `slot`.
pub(crate) fn aid(ctx: &Ctx, kit: &Kit, slot: Option<Slot>, hits: &[Hit], rank: u8) -> Vec<Packet> {
    let way = Way { rank, ..Way::default() };
    let share = |hit: &Hit| if hit.when == When::Always { 1.0 } else { guess::AT_BEST };
    let given = hits.iter().filter(|hit| words::damage(hit.kind).is_none() && hit.when != When::Total);
    let packets = given.map(|hit| (hit.source.as_str(), packet(ctx, hit, &way, share(hit)))).collect();
    whom::sent(ctx, kit, slot, packets)
}

/// `packets` whenever `on` happens, every `cooldown` seconds at most.
pub(crate) fn whenever(on: Event, cooldown: f64, packets: Vec<Packet>) -> Option<Effect> {
    let does = combat::Ability { cooldown, packets, range: guess::FAR, ..Default::default() };
    (!does.packets.is_empty()).then(|| Effect::Triggered { on, when: Vec::new(), does: Box::new(does) })
}
