use combat::{Counted, Crowd, Effect};

use super::amount::{formula, short, strikes};
use super::cast::{ability, held};

pub(super) fn effect(of: &Effect) -> String {
    match of {
        Effect::OnHit { kind, damage } => format!("on-hit {kind:?} [{}]", formula(damage)),
        Effect::AfterCast { hits, cooldown, crowd } => {
            format!("attack after a cast, every {} s: {}{}", short(*cooldown), strikes(hits), with(crowd))
        }
        Effect::OnCooldown { counted: by, cooldown, hits } => {
            format!("{} every {} s: {}", counted(*by), short(*cooldown), strikes(hits))
        }
        Effect::EveryNth { counted: by, every, per_target, hits, per_stack, crowd } => {
            let target = if *per_target { " on one target" } else { "" };
            let before =
                if per_stack.is_empty() { String::new() } else { format!("; each before: {}", strikes(per_stack)) };
            format!("every {every} {}{target}: {}{before}{}", counted(*by), strikes(hits), with(crowd))
        }
        Effect::Stored { counted: by, max, release, while_held, first, each, .. } => format!(
            "stacks up to {max} from {}, spent by {release:?}: held {}/s; first {}; each {}",
            counted(*by),
            strikes(while_held),
            strikes(first),
            strikes(each)
        ),
        Effect::Mark { applied, spent, seconds, hits, crowd } => format!(
            "marked by {} for {} s, spent by {}: {}{}",
            counted(*applied),
            short(*seconds),
            counted(*spent),
            strikes(hits),
            with(crowd)
        ),
        Effect::Burn { applied, seconds, hits } => {
            format!("burn from {} for {} s: {}/s", counted(*applied), short(*seconds), strikes(hits))
        }
        Effect::AttackIs { hits } => format!("attacks are: {}", strikes(hits)),
        Effect::SecondAttack(second) => format!(
            "a second attack in turns, {} farther, {} beside its target: {}",
            short(second.further),
            short(second.beside),
            strikes(&second.hits)
        ),
        Effect::Armed { ability, held, flight_seconds, hits } => format!(
            "ability {ability} arms up to {held} weapons, {} s in the air: {}",
            short(*flight_seconds),
            strikes(hits)
        ),
        Effect::Triggered { on, when, does } => {
            let only = if when.is_empty() { String::new() } else { format!(" if {when:?}") };
            format!("on {on:?}{only}: {}", ability(does))
        }
        Effect::NthBeside(combat::NthBeside { counted: by, every, targets, hits }) => {
            format!("every {every} {} on one target, {} beside it: {}", counted(*by), short(*targets), strikes(hits))
        }
        other => format!("{other:?}"),
    }
}

fn counted(by: Counted) -> String {
    let casts: Vec<String> = (0..16).filter(|n| by.abilities & (1 << n) != 0).map(|n: u32| n.to_string()).collect();
    match (by.attacks, casts.is_empty()) {
        (true, true) => "attacks".to_string(),
        (true, false) => format!("attacks and abilities {}", casts.join(",")),
        (false, true) => "nothing".to_string(),
        (false, false) => format!("abilities {}", casts.join(",")),
    }
}

fn with(crowd: &Crowd) -> String {
    let all = held(&crowd.controls, &crowd.slows);
    if all.is_empty() {
        String::new()
    } else {
        format!("; {}", all.join(", "))
    }
}
