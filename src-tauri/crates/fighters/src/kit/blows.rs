//! What a champion's sheet adds to each of its attacks for good, and the blows beside the attack
//! that apply on-hit effects once more.

use combat::{Counted, Effect};
use gamedata::kit::{Ability, Hit, Kit, Mechanic, Slot, Timing};

use super::hits;
use super::mechanics::{again, is_a_blow, on_hit};
use crate::context::Ctx;
use crate::formula::number;
use crate::left_out::{LeftOut, Why};

/// The effects of `dealt`, all that one sheet adds to every attack.
pub(super) fn on_attacks(ctx: &Ctx, kit: &Kit, slot: Slot, dealt: &[&Hit], rank: u8) -> Vec<Effect> {
    let more: f64 = dealt.iter().filter(|hit| is_a_blow(hit)).map(|hit| applied(ctx, kit, slot, hit, rank)).sum();
    let repeated = again(more);
    let times = if repeated.is_some() { 1.0 + more.min(1.0) } else { 1.0 };
    // They are on-hit effects there, which the blow would repeat with the rest; the sheet already
    // says what each of them adds to a whole attack, that blow included.
    let once = |hit: &&Hit| {
        let strikes = |share| hits::strikes(ctx, std::slice::from_ref(*hit), rank, share);
        // Sent off by the attack itself, whatever else applies on-hit effects.
        if hit.on_attack {
            vec![each_attack(strikes(1.0))]
        } else {
            on_hit(ctx, strikes(1.0 / times))
        }
    };
    let mut out: Vec<Effect> = dealt.iter().flat_map(once).collect();
    out.extend(repeated);
    out
}

/// Damage of every attack made, and of nothing that only applies on-hit effects.
fn each_attack(hits: Vec<combat::Strike>) -> Effect {
    let crowd = Default::default();
    Effect::EveryNth { counted: Counted::ATTACKS, every: 1, per_target: false, hits, per_stack: Vec::new(), crowd }
}

/// How many times over a blow applies on-hit effects: once each time it lands, unless the sheet
/// says another share.
fn applied(ctx: &Ctx, kit: &Kit, slot: Slot, hit: &Hit, rank: u8) -> f64 {
    let said = kit.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::OnHitShare { slot: of, hit: named, share } if *of == slot && *named == hit.source => Some(share),
        _ => None,
    });
    said.map_or(hit.count, |share| number(ctx, share, rank)).max(0.0)
}

/// The on-hit effects one use of a key applies, where the sheet says a share for each of its hits.
pub(super) fn shares(ctx: &Ctx, kit: &Kit, sheet: &Ability, rank: u8) -> f64 {
    let share = |mechanic: &Mechanic| match mechanic {
        Mechanic::OnHitShare { slot, hit, share } if *slot == sheet.slot => {
            let lands = sheet.hits.iter().find(|own| own.source == *hit).map_or(1.0, |own| own.count);
            Some(number(ctx, share, rank).max(0.0) * lands)
        }
        _ => None,
    };
    kit.mechanics.iter().filter_map(share).sum()
}

/// A share of on-hit effects for a hit of the passive that no attack carries has nowhere to go.
pub(super) fn heard(ctx: &Ctx, kit: &Kit, slot: Slot, named: &str) {
    let carried = |hit: &Hit| hit.source == named && hit.timing == Timing::PerAttack && is_a_blow(hit);
    let passives = kit.abilities.iter().filter(|sheet| sheet.slot == Slot::P);
    if slot == Slot::P && !passives.flat_map(|sheet| &sheet.hits).any(carried) {
        ctx.note(|| LeftOut::new("P", format!("{named}: the on-hit effects it applies"), Why::NoWord, 0.0));
    }
}
