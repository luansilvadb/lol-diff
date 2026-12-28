//! The rules that change a fighter's own numbers (`Effect::Rule`).

use super::cast::Cast;
use super::compile_heals;
use super::defense::Defense;
use super::lower::Against;
use super::offense::{Cycle, Extra, Offense};
use super::sanitize::{number, share};
use super::slots::named;
use crate::input::{Filter, Rule, Stats};
use crate::rules::pace::MAX_HASTE;
use crate::sim::constants::MAX_CASTS;

fn reach(distance: f64) -> f64 {
    number(distance, 0.0, 20_000.0)
}

/// Run after the abilities and the other effects are compiled.
pub(crate) fn lower(
    rule: &Rule,
    ctx: &Against,
    casts: &mut [Cast],
    offense: &mut Offense,
    defense: &mut Defense,
    stats: &mut Stats,
) {
    let own = 100.0 + stats.ability_haste.clamp(0.0, MAX_HASTE);
    match rule {
        Rule::Haste { abilities, haste } => {
            let faster = (own + number(*haste, -MAX_HASTE, MAX_HASTE)).max(10.0) / own;
            for (index, cast) in casts.iter_mut().enumerate() {
                if named(*abilities, index) {
                    cast.recharge = (cast.recharge * faster).min(1.0);
                }
            }
        }
        Rule::Quiet { by, quieted, seconds } => offense.extras.push(Extra::Quiet {
            by: *by,
            quieted: *quieted,
            seconds: ctx.felt(number(*seconds, 0.25, 120.0)),
        }),
        Rule::Tempo {
            abilities,
            per_bonus,
            at_most,
        } => {
            for (index, cast) in casts.iter_mut().enumerate() {
                if named(*abilities, index) {
                    cast.tempo = Some((share(*per_bonus), number(*at_most, 0.0, 0.9)));
                }
            }
        }
        Rule::Empower { share, of } => {
            let by = 1.0 + number(*share, -0.95, 10.0);
            let empower = &mut offense.empower;
            match of {
                Filter::Physical => empower.kinds[0] *= by,
                Filter::Magic => empower.kinds[1] *= by,
                Filter::MagicAndTrue => {
                    empower.kinds[1] *= by;
                    empower.kinds[2] *= by;
                }
                Filter::Attacks => empower.attacks *= by,
                Filter::Abilities => empower.masks.push((u16::MAX, by)),
                Filter::Of(mask) => empower.masks.push((*mask, by)),
                Filter::Crits => stats.crit_damage = (stats.crit_damage * by).clamp(1.0, 10.0),
            }
        }
        Rule::OnHitAgain { share: again } => {
            offense.again += number(*again, 0.0, 10.0);
        }
        Rule::HitsMore { abilities, hits } => {
            // Said of each count of the holder, it is still the same landing.
            let more = number(*hits, 1.0, 20.0) - 1.0;
            match offense.further.iter_mut().find(|(of, _)| of == abilities) {
                Some((_, known)) => *known = known.max(more),
                None => offense.further.push((*abilities, more)),
            }
        }
        Rule::Block { flat, at_most } => {
            defense.block = Some((ctx.amount(flat), share(*at_most)));
        }
        Rule::Defer {
            share: later,
            seconds,
        } => defense.defer = Some((share(*later), number(*seconds, 0.25, 60.0))),
        Rule::Redirect {
            share: taken,
            of,
            within,
        } => defense.redirect = Some((share(*taken), *of, reach(*within))),
        Rule::AllyVamp {
            share: back,
            of,
            within,
        } => defense.ally_vamp = Some((share(*back), *of, reach(*within))),
        Rule::Overheal { cap } => defense.overheal = Some(ctx.amount(cap)),
        // Compiled with the other effects, which know which one each is.
        Rule::Hatch { .. } | Rule::PastDeath { .. } => {}
        Rule::Heals(heals) => compile_heals::lower(heals, ctx, &mut offense.mending),
        Rule::AttacksCount { counted, share } => {
            for cycle in offense
                .cycles
                .iter_mut()
                .filter(|cycle| cycle.counted == *counted)
            {
                cycle.attack_share = number(*share, 0.0, 1.0);
            }
        }
        Rule::ComesCounted { counted, already } => {
            let same = |cycle: &&mut Cycle| cycle.counted == *counted && !cycle.per_target;
            for cycle in offense.cycles.iter_mut().filter(same) {
                // Two that speak of one count tell of the same uses: the larger holds.
                cycle.already = cycle.already.max(number(*already, 0.0, cycle.every - 1.0));
            }
        }
        Rule::CountsTimes { ability, times } => {
            if usize::from(*ability) < casts.len().min(MAX_CASTS) {
                let times = number(*times, 0.0, 100.0);
                // Two counts that speak of one key tell of the same use: the larger holds.
                match offense.times.iter_mut().find(|(of, _)| of == ability) {
                    Some((_, known)) => *known = known.max(times),
                    None => offense.times.push((*ability, times)),
                }
            }
        }
    }
}
