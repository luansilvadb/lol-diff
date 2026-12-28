//! The simulator takes so many abilities and triggered effects and no more. What the same thing sets
//! off is put together first; of what is still past that, the slightest goes, then the last ones, and
//! is told to whoever asks where things came from.

use combat::{Ability, BoostStat, Condition, Counted, Effect, Event, Packet, PacketEffect, MAX_CASTS, MAX_TRIGGERED};

use crate::assemble::Origins;
use crate::left_out::{LeftOut, Why};

fn dropped(from: &str, what: &str) -> LeftOut {
    LeftOut::new(from, what, Why::NoRoom, 0.0)
}

/// Of `all` abilities, the first ones stayed.
pub(crate) fn fit_abilities(all: usize, origins: Option<&mut Origins>) {
    let Some(origins) = origins.filter(|_| all > MAX_CASTS) else { return };
    let gone = origins.abilities.split_off(MAX_CASTS.min(origins.abilities.len()));
    origins.dropped.extend(gone.iter().map(|from| dropped(from, "ability")));
}

/// Whether two effects differ only in what they give: the same thing sets both off, as often, as far
/// and on as many.
fn alike(one: &Effect, other: &Effect) -> bool {
    let (Effect::Triggered { on, when, does }, Effect::Triggered { on: also, when: too, does: more }) = (one, other)
    else {
        return false;
    };
    let bare = |ability: &Ability| Ability {
        packets: Vec::new(),
        controls: Vec::new(),
        slows: Vec::new(),
        on_hit: 0.0,
        resets_attack: false,
        ..ability.clone()
    };
    on == also && when == too && bare(does) == bare(more)
}

/// One event for both, where the two give the very same thing at different moments and neither waits
/// between two uses: a cooldown given back by one key and by another is given back by either.
fn either(one: &Effect, other: &Effect) -> Option<Event> {
    let (Effect::Triggered { on, when, does }, Effect::Triggered { on: also, when: too, does: more }) = (one, other)
    else {
        return None;
    };
    if when != too || does != more || does.cooldown > 0.0 {
        return None;
    }
    match (on, also) {
        (Event::Cast(a), Event::Cast(b)) if a & b == 0 => Some(Event::Cast(a | b)),
        (Event::Counted(a), Event::Counted(b)) if a.abilities & b.abilities == 0 && !(a.attacks && b.attacks) => {
            let (attacks, abilities) = (a.attacks || b.attacks, a.abilities | b.abilities);
            Some(Event::Counted(Counted { attacks, abilities }))
        }
        _ => None,
    }
}

/// Puts each effect into the first one like it, so that they take one place and nothing is lost.
fn join(effects: &mut Vec<Effect>, mut origins: Option<&mut Origins>) {
    let mut n = 0;
    while n < effects.len() {
        // "Full stacks" means those declared just before whoever asks: what asks stays where it is.
        if matches!(&effects[n], Effect::Triggered { when, .. } if when.contains(&Condition::StacksFull)) {
            n += 1;
            continue;
        }
        let before = &effects[..n];
        // The moments first: what they set off may then join a third one.
        let moments = before.iter().enumerate().find_map(|(at, one)| Some((at, either(one, &effects[n])?)));
        let first = moments.map(|(at, _)| at).or_else(|| before.iter().position(|one| alike(one, &effects[n])));
        let Some(first) = first else {
            n += 1;
            continue;
        };
        let gone = effects.remove(n);
        let Effect::Triggered { does: more, .. } = gone else { continue };
        let Some(Effect::Triggered { on, does, .. }) = effects.get_mut(first) else { continue };
        if let Some((_, event)) = moments {
            *on = event;
        } else {
            does.packets.extend(more.packets);
            does.controls.extend(more.controls);
            does.slows.extend(more.slows);
            does.on_hit += more.on_hit;
            does.resets_attack |= more.resets_attack;
        }
        if let Some(origins) = origins.as_deref_mut().filter(|origins| n < origins.effects.len()) {
            let from = origins.effects.remove(n);
            if let Some(kept) = origins.effects.get_mut(first).filter(|kept| **kept != from) {
                *kept = format!("{kept} + {from}");
            }
        }
    }
}

/// Whether all it gives is speed to walk or mana: what a fight misses the least.
fn slight(effect: &Effect) -> bool {
    let Effect::Triggered { does, .. } = effect else { return false };
    let light = |packet: &Packet| {
        let walks = |stat: BoostStat| matches!(stat, BoostStat::MoveSpeed | BoostStat::FlatMoveSpeed);
        match packet.effect {
            PacketEffect::Boost { stat, .. } => walks(stat),
            PacketEffect::Mana => true,
            _ => false,
        }
    };
    does.controls.is_empty() && does.slows.is_empty() && does.on_hit <= 0.0 && does.packets.iter().all(light)
}

pub(crate) fn fit_triggered(effects: &mut Vec<Effect>, mut origins: Option<&mut Origins>) {
    let triggered = |effect: &Effect| matches!(effect, Effect::Triggered { .. });
    let past =
        |effects: &[Effect]| effects.iter().filter(|effect| triggered(effect)).count().saturating_sub(MAX_TRIGGERED);
    if past(effects) == 0 {
        return;
    }
    join(effects, origins.as_deref_mut());
    for _ in 0..past(effects) {
        let last = effects.iter().rposition(slight).or_else(|| effects.iter().rposition(triggered));
        let Some(last) = last else { return };
        effects.remove(last);
        if let Some(origins) = origins.as_deref_mut().filter(|origins| last < origins.effects.len()) {
            let from = origins.effects.remove(last);
            origins.dropped.push(dropped(&from, "triggered effect"));
        }
    }
}

#[cfg(test)]
mod tests {
    use combat::{Aim, Formula, PacketEffect};

    use super::*;

    fn gives(on: Event, cooldown: f64, effect: PacketEffect, amount: f64) -> Effect {
        let packets = vec![crate::kit::packet(effect, Formula::flat(amount), Aim::Caster)];
        let does = Box::new(Ability { cooldown, packets, ..Default::default() });
        Effect::Triggered { on, when: Vec::new(), does }
    }

    fn healed(effects: &[Effect]) -> f64 {
        let of = |effect: &Effect| match effect {
            Effect::Triggered { does, .. } => does.packets.iter().map(|packet| packet.amount.flat).sum(),
            _ => 0.0,
        };
        effects.iter().map(of).sum()
    }

    fn named(effects: &[Effect]) -> Origins {
        Origins { effects: (0..effects.len()).map(|n| n.to_string()).collect(), ..Default::default() }
    }

    #[test]
    fn what_one_moment_sets_off_takes_one_place_and_none_is_lost() {
        // Thirty on each attack, four more on two keys: the same gift of either key is one.
        let mut effects: Vec<Effect> =
            (0..30).map(|n| gives(Event::Counted(Counted::ATTACKS), 0.0, PacketEffect::Heal, f64::from(n))).collect();
        effects.extend([1, 2, 4, 8].map(|key| gives(Event::Cast(key), 0.0, PacketEffect::Heal, 7.0)));
        let whole = healed(&effects) - 3.0 * 7.0;
        let mut origins = named(&effects);
        fit_triggered(&mut effects, Some(&mut origins));
        assert_eq!((effects.len(), origins.effects.len(), origins.dropped.len()), (2, 2, 0));
        assert_eq!(healed(&effects), whole);
        assert!(matches!(effects[1], Effect::Triggered { on: Event::Cast(15), .. }), "{:?}", effects[1]);
    }

    #[test]
    fn past_the_limit_what_only_walks_faster_goes_first() {
        let speed = PacketEffect::Boost { stat: BoostStat::MoveSpeed, seconds: 2.0 };
        let mut effects = vec![gives(Event::Start, 1.0, speed, 0.2)];
        // Different cooldowns cannot share a place.
        effects.extend((0..=MAX_TRIGGERED).map(|n| gives(Event::Every, n as f64 + 1.0, PacketEffect::Heal, 1.0)));
        let mut origins = named(&effects);
        fit_triggered(&mut effects, Some(&mut origins));
        assert_eq!((effects.len(), healed(&effects)), (MAX_TRIGGERED, MAX_TRIGGERED as f64));
        let gone: Vec<String> = origins.dropped.iter().map(|left| left.from.clone()).collect();
        assert_eq!(gone, ["0".to_string(), (MAX_TRIGGERED + 1).to_string()]);
    }

    #[test]
    fn what_waits_for_full_stacks_is_not_joined_with_anothers() {
        let mut waiting = gives(Event::Every, 1.0, PacketEffect::Heal, 1.0);
        if let Effect::Triggered { when, .. } = &mut waiting {
            when.push(Condition::StacksFull);
        }
        let mut effects = vec![waiting.clone(), waiting];
        join(&mut effects, None);
        assert_eq!(effects.len(), 2);
    }
}
