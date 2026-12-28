//! One headline per mechanic, then what it deals, holds and gives.

use gamedata::kit::{Boost, Control, Hit, Mechanic, State};

use super::parts;

#[derive(Default)]
struct Held<'a> {
    hits: Vec<(&'static str, &'a [Hit])>,
    controls: &'a [Control],
    boosts: &'a [Boost],
    states: &'a [State],
}

fn held(of: &Mechanic) -> Held<'_> {
    use Mechanic as M;
    let mut held = Held::default();
    match of {
        M::EveryNth { hits, per_stack, controls, boosts, .. } => {
            held.boosts = boosts;
            (held.hits, held.controls) = (vec![("", hits.as_slice()), ("per stack ", per_stack.as_slice())], controls);
        }
        M::Stored { while_held, first, each, at_max, .. } => {
            held.hits = vec![("while held ", while_held), ("first ", first), ("each ", each)];
            held.boosts = at_max;
        }
        M::AfterCast { hits, controls, .. }
        | M::Mark { hits, controls, .. }
        | M::OnCooldown { hits, controls, .. }
        | M::Later { hits, controls, .. }
        | M::Spreads { hits, controls, .. } => {
            (held.hits, held.controls) = (vec![("", hits.as_slice())], controls);
        }
        M::Recast { hits, .. } | M::Proxy { hits, .. } | M::Echo { hits, .. } => held.hits = vec![("", hits)],
        M::AttackIs { hits } | M::WhileReady { hits, .. } => held.hits = vec![("", hits)],
        M::Magazine { last, .. } => held.hits = vec![("last shot ", last)],
        M::SwapsAttack { hits, boosts, .. } => (held.hits, held.boosts) = (vec![("", hits.as_slice())], boosts),
        M::Stacking { boosts, .. } | M::Counter { boosts, .. } | M::Transform { boosts, .. } => held.boosts = boosts,
        M::During { hits, controls, boosts, states, .. } => {
            held = Held { hits: vec![("", hits.as_slice())], controls, boosts, states };
        }
        M::Milestone { hits, controls, boosts, .. } => {
            held = Held { hits: vec![("", hits.as_slice())], controls, boosts, states: &[] };
        }
        M::Weaken { boosts, .. } => held.boosts = boosts,
        M::PastDeath { hits, .. } => held.hits = vec![("", hits)],
        M::Awakens { hits, boosts, .. } => (held.hits, held.boosts) = (vec![("", hits.as_slice())], boosts),
        M::Evolves { hits, states, .. } => (held.hits, held.states) = (vec![("", hits.as_slice())], states),
        M::InForm { hits, controls, boosts, .. } => {
            held = Held { hits: vec![("", hits.as_slice())], controls, boosts, states: &[] };
        }
        M::Lifeline { hits, .. } | M::Building { hits, .. } | M::OnLone { hits, .. } => held.hits = vec![("", hits)],
        M::AtMaxStacks { hits, .. } | M::EachOnCooldown { hits, .. } => held.hits = vec![("", hits)],
        M::Primed { hits, controls, .. } => (held.hits, held.controls) = (vec![("", hits.as_slice())], controls),
        M::BuildsUp { least, most, .. } => held.hits = vec![("least ", least), ("most ", most)],
        _ => {}
    }
    held
}

// The fields that are not lists of effects, as the type names them.
fn headline(of: &Mechanic) -> String {
    let written = serde_json::to_value(of).unwrap_or_default();
    let Some((name, fields)) = written.as_object().and_then(|o| o.iter().next()) else {
        return format!("{of:?}");
    };
    let effects = [
        "hits",
        "per_stack",
        "controls",
        "while_held",
        "first",
        "each",
        "at_max",
        "last",
        "boosts",
        "states",
        "least",
        "most",
        "refunds",
    ];
    let fields: Vec<String> = fields
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, value)| {
            !effects.contains(&key.as_str()) && !matches!(key.as_str(), "cooldown" | "total") && !value.is_object()
        })
        .map(|(key, value)| format!("{key}={}", value.to_string().replace('"', "")))
        .collect();
    let mut text = format!("{name} {}", fields.join(" "));
    match of {
        Mechanic::OnCooldown { cooldown, .. } => text += &format!(" cooldown={}", parts::formula(cooldown)),
        Mechanic::RapidFire { total: Some(total), .. } => text += &format!(" total={}", parts::formula(total)),
        Mechanic::During { seconds, cooldown_less, .. } => {
            text += &seconds.as_ref().map_or(String::new(), |s| format!(" seconds={}", parts::formula(s)));
            text += &cooldown_less.as_ref().map_or(String::new(), |c| format!(" cooldown_less={}", parts::formula(c)));
        }
        Mechanic::EveryNth { target_wait: Some(wait), .. } => text += &format!(" target_wait={}", parts::formula(wait)),
        Mechanic::Lifeline { cooldown, .. } => text += &format!(" cooldown={}", parts::formula(cooldown)),
        Mechanic::Drain { seconds, share, .. } => {
            text += &seconds.as_ref().map_or(String::new(), |s| format!(" seconds={}", parts::formula(s)));
            text += &format!(" share={}", parts::formula(share));
        }
        Mechanic::DealtAgain { share, .. } => text += &format!(" share={}", parts::formula(share)),
        Mechanic::EnemyStasis { seconds, .. }
        | Mechanic::Isolates { seconds, .. }
        | Mechanic::Quiets { seconds, .. }
        | Mechanic::BlocksFirst { seconds, .. } => text += &format!(" seconds={}", parts::formula(seconds)),
        Mechanic::Extends { seconds, .. } => text += &format!(" seconds={}", parts::formula(seconds)),
        Mechanic::ExecuteUnder { health, .. } => text += &format!(" health={}", parts::formula(health)),
        Mechanic::Banks { dealt, taken, least, most, healed, .. } => {
            for (name, value) in
                [("dealt", dealt), ("taken", taken), ("least", least), ("most", most), ("healed", healed)]
            {
                text += &format!(" {name}={}", parts::formula(value));
            }
        }
        Mechanic::OnHitShare { share, .. } => text += &format!(" share={}", parts::formula(share)),
        Mechanic::Evolves { stat, refunds, .. } => {
            text += &format!(" stat={:?} {:?}", stat.scope, stat.stat);
            for back in refunds {
                let share = back.refund.share.as_ref().map_or(String::new(), parts::formula);
                text += &format!(" refund on {:?} share {share}", back.on);
            }
        }
        Mechanic::GivesBack { first, share, most, missed, .. } => {
            text += &format!(" first={} share={}", parts::formula(first), parts::formula(share));
            text += &most.as_ref().map_or(String::new(), |m| format!(" most={}", parts::formula(m)));
            text += &missed.as_ref().map_or(String::new(), |m| format!(" missed={}", parts::formula(m)));
        }
        Mechanic::Spreads { cooldown: Some(cooldown), .. } => {
            text += &format!(" cooldown={}", parts::formula(cooldown))
        }
        Mechanic::KeepsMore { share, .. } => text += &format!(" share={}", parts::formula(share)),
        Mechanic::Shrugs { cooldown } => text += &format!(" cooldown={}", parts::formula(cooldown)),
        Mechanic::Pierces { armor, .. } => text += &format!(" armor={}", parts::formula(armor)),
        Mechanic::Ramps { sooner, stronger, .. } => {
            text += &format!(" sooner={} stronger={}", parts::formula(sooner), parts::formula(stronger));
        }
        Mechanic::CountsSooner { seconds, .. } => text += &format!(" seconds={}", parts::formula(seconds)),
        Mechanic::Weaken { seconds, .. } => text += &format!(" seconds={}", parts::formula(seconds)),
        Mechanic::EachOnCooldown { cooldown, .. } => text += &format!(" cooldown={}", parts::formula(cooldown)),
        Mechanic::QuickerBy { less, .. } => text += &format!(" less={}", parts::formula(less)),
        Mechanic::SplitsAttack { share, .. } => text += &format!(" share={}", parts::formula(share)),
        Mechanic::KeyHaste { amount, .. } => text += &format!(" amount={}", parts::formula(amount)),
        Mechanic::KeepsDamage { share, max, healed, .. } => {
            text += &format!(" share={}", parts::formula(share));
            text += &max.as_ref().map_or(String::new(), |m| format!(" max={}", parts::formula(m)));
            text += &healed.as_ref().map_or(String::new(), |h| format!(" healed={}", parts::formula(h)));
        }
        Mechanic::Revive { cooldown, health, exposed, .. } => {
            text += if *exposed { " exposed" } else { "" };
            text += &cooldown.as_ref().map_or(String::new(), |c| format!(" cooldown={}", parts::formula(c)));
            text += &format!(" health={}", parts::formula(health));
        }
        _ => {}
    }
    text
}

pub fn lines(of: &Mechanic) -> Vec<String> {
    let held = held(of);
    let mut lines = vec![format!("  {}", headline(of))];
    for (label, hits) in held.hits {
        lines.extend(hits.iter().map(|h| format!("    {label}{}", parts::hit(h))));
    }
    lines.extend(held.controls.iter().map(|c| format!("    {}", parts::control(c))));
    lines.extend(held.boosts.iter().map(|b| format!("    {}", parts::boost(b))));
    lines.extend(held.states.iter().map(|s| format!("    {}", parts::state(s))));
    lines
}
