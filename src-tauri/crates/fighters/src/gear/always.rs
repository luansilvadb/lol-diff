//! Pieces that hold all the time: most are stats, the rest lasting effects.

use combat::{Against, AllyPick, Effect, Event, Rule as Fight};
use gamedata::gear::{Condition, Convert, DamageFilter, Effect as Does, GearStat, On, Piece};
use gamedata::kit::StateKind;

use super::aims::How;
use super::carry::carry;
use super::plan::Group;
use super::wait::hasted;
use super::{amplify, keep, shared, trigger};
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::late::Late;
use crate::left_out::{LeftOut, Why};
use crate::stats::{How as Way, Rule};
use crate::words;

pub(super) fn piece<'a>(ctx: &Ctx, piece: &'a Piece, out: &mut Group<'a>) {
    let live = keep::live(piece);
    let for_some = piece.conditions.contains(&Condition::ImmobilizingAbility);
    let units = keep::units(piece);
    for does in &piece.effects {
        if live.is_empty() && !for_some && piece.on == On::Owner {
            if let Some(rule) = rule(does) {
                out.rules.push((rule, units));
                continue;
            }
        }
        let made =
            Late::new(ctx, move |ctx| if keep::holds(ctx, piece) { effect(ctx, piece, does) } else { Vec::new() });
        if !matches!(&made, Late::Ready(made) if made.is_empty()) {
            out.effects.push(made);
        }
    }
}

/// A stat the owner simply has.
fn rule(does: &Does) -> Option<Rule<'_>> {
    let add = |to, amount, cap| Some(Rule { to, how: Way::Add { amount, rank: 1, times: 1.0, cap } });
    match does {
        Does::Grant(grant) if grant.seconds.is_none() => add(grant.stat, &grant.amount, grant.cap.as_ref()),
        Does::Convert(convert) if !moves(&convert.amount) => add(convert.to, &convert.amount, None),
        Does::Boost(boost) if boost.duration.is_none() => add(words::lasting(boost.stat)?, &boost.amount, None),
        Does::Multiply(more) => Some(Rule { to: more.stat, how: Way::Share { scope: more.scope, share: more.share } }),
        _ => None,
    }
}

/// It follows the owner's health during the fight.
fn moves(formula: &gamedata::kit::Formula) -> bool {
    use gamedata::kit::{Factor, Stat};
    let health = [Stat::MissingHealth, Stat::MissingHealthFraction, Stat::CurrentHealth, Stat::CurrentHealthFraction];
    formula.terms.iter().flat_map(|term| &term.factors).any(|factor| match factor {
        Factor::Stat(of) => health.contains(&of.stat),
        Factor::Part(part) => moves(part),
        Factor::Stacks(_) => false,
    })
}

fn effect(ctx: &Ctx, piece: &Piece, does: &Does) -> Vec<Effect> {
    let live = keep::live(piece);
    let one = |effect| vec![effect];
    match does {
        Does::Amplify(more) if more.seconds.is_none() => one(amplify::lasting(ctx, more, &live)),
        // With nobody else to hurt whoever takes more, it is more damage for the owner.
        Does::Expose(more) if more.seconds.is_none() && ctx.who.alone => one(amplify::lasting(ctx, more, &live)),
        Does::Mitigate(less) if less.seconds.is_none() && less.flat => {
            let at_most = less.at_most.unwrap_or(0.5);
            one(Effect::Rule(Fight::Block { flat: lower(ctx, &less.amount, 1), at_most }))
        }
        Does::Mitigate(less) if less.seconds.is_none() => {
            one(Effect::Reduce { share: number(ctx, &less.amount, 1), against: against(less.of) })
        }
        Does::State(state) if state.kind == StateKind::SpellShield => {
            one(Effect::SpellShield { cooldown: hasted(ctx, piece, &[piece]) })
        }
        Does::Overheal { cap } => one(Effect::Rule(Fight::Overheal { cap: lower(ctx, cap, 1) })),
        Does::Redirect { .. } if ctx.who.alone => Vec::new(),
        Does::Redirect { share } => {
            let of = if piece.on == On::Allies { AllyPick::Others } else { BOUND };
            one(Effect::Rule(Fight::Redirect { share: number(ctx, share, 1), of, within: tether(piece) }))
        }
        Does::Grant(grant) if grant.stat == GearStat::AbilityHaste && live.is_empty() => {
            let haste = number(ctx, &grant.amount, 1);
            one(Effect::Rule(Fight::Haste { abilities: ctx.who.casts.immobilizing, haste }))
        }
        Does::ForAttacks { effects, .. } => opening_speed(ctx, effects),
        Does::Convert(convert) => kept_up(ctx, piece, &live, |ctx, how, out| follow(ctx, convert, how, out)),
        _ => kept_up(ctx, piece, &live, |ctx, how, out| carry(ctx, does, how, out)),
    }
}

/// A stat that follows the fight, renewed all along it.
fn follow(ctx: &Ctx, convert: &Convert, how: &How, out: &mut combat::Ability) {
    let physical = convert.to == GearStat::AdaptiveForce && ctx.known().physical;
    let Some((stat, unit)) = words::grant(convert.to, physical) else { return };
    let amount = scaled(lower(ctx, &convert.amount, 1), unit);
    let effect = combat::PacketEffect::Boost { stat, seconds: how.seconds.unwrap_or(1.0) };
    out.packets.push(crate::kit::packet(effect, amount, combat::Aim::Caster));
}

/// Something that holds only while the conditions do: given again every second.
fn kept_up(
    ctx: &Ctx,
    piece: &Piece,
    live: &[combat::Condition],
    fill: impl Fn(&Ctx, &How, &mut combat::Ability),
) -> Vec<Effect> {
    let how = How { seconds: Some(AGAIN * 1.25), ..How::of(ctx, piece) };
    let range = piece.radius.or(piece.range).unwrap_or(guess::FAR);
    let shared = shared::rule(ctx, std::iter::once(piece));
    let mut does = combat::Ability { cooldown: AGAIN, range, shared, ..Default::default() };
    how.spread(&mut does);
    fill(ctx, &how, &mut does);
    if trigger::nothing(&does) {
        return Vec::new();
    }
    vec![Effect::Triggered { on: Event::Every, when: live.to_vec(), does: Box::new(does) }]
}

/// Healing by a share of what an ally deals, `share` of it. Nobody stands beside one that is alone.
pub(super) fn off_ally<'a>(ctx: &Ctx, piece: &'a Piece, share: f64, out: &mut Group<'a>) {
    if ctx.who.alone {
        ctx.note(|| LeftOut::new(&piece.name, "healing off what an ally deals", Why::NoAlly, share));
        return;
    }
    let vamp = Fight::AllyVamp { share, of: BOUND, within: tether(piece) };
    out.effects.push(Late::Ready(vec![Effect::Rule(vamp)]));
}

/// Whoever is chosen before the fight is whoever matters most in it.
const BOUND: AllyPick = AllyPick::Strongest;

/// How near an ally has to stay for what binds the two to hold.
fn tether(piece: &Piece) -> f64 {
    piece.radius.or(piece.range).unwrap_or(guess::FAR)
}

const AGAIN: f64 = 1.0;
/// Seconds before the first attack of a fight, while momentum lasts.
const WALKING_IN: f64 = 2.0;

/// Speed that holds until the first attack.
fn opening_speed(ctx: &Ctx, effects: &[Does]) -> Vec<Effect> {
    let speed = |does: &Does| match does {
        Does::Boost(boost) => Some(number(ctx, &boost.amount, 1) / crate::context::ordinary().move_speed),
        _ => None,
    };
    let share: f64 = effects.iter().filter_map(speed).sum();
    vec![Effect::Speed { share, seconds: WALKING_IN }]
}

fn against(of: DamageFilter) -> Against {
    match of {
        DamageFilter::All | DamageFilter::Ultimate => Against::All,
        DamageFilter::Physical => Against::Physical,
        DamageFilter::Magic => Against::Magic,
        DamageFilter::MagicAndTrue => Against::MagicAndTrue,
        DamageFilter::Attacks => Against::Attacks,
        DamageFilter::Abilities => Against::Abilities,
        DamageFilter::Crits => Against::Criticals,
    }
}
