//! Damage leaving one fighter and landing in an enemy's mail.

use super::constants::MAX_SIDE;
use super::turn::{Step, Turn};
use crate::model::cast::Damage;

/// Damage of type `kind` on enemy `k`, before anything of the defender applies.
#[inline]
pub(crate) fn strike(step: &mut Step, turn: &Turn, k: usize, kind: usize, raw: f64, attack: bool) {
    let j = turn.foes.first + k;
    let perks = &step.roster.units[j].perks;
    let amplified = raw * turn.foes.amp[k];
    let through = [turn.foes.physical[k], turn.foes.magic[k], 1.0][kind];
    let taken = if attack {
        perks.take_all * perks.take_attacks
    } else {
        perks.take_all
    };
    let dealt = amplified * through * taken;
    let inbox = &mut step.inbox[j];
    inbox.damage[turn.local] += dealt;
    if attack {
        inbox.attack_damage[turn.local] += dealt;
    }
    // Negative resistances amplify instead; that is no one's prevention.
    inbox.blocked += (amplified - dealt).max(0.0);
}

/// `times` copies of a per-type damage on every enemy, `hits[k]` of them landing on enemy `k`.
pub(crate) fn volley(
    step: &mut Step,
    turn: &Turn,
    damage: &Damage,
    hits: &[f64; MAX_SIDE],
    times: f64,
    attack: bool,
) {
    for (kind, amount) in damage.iter().enumerate() {
        if amount.is_zero() {
            continue;
        }
        let hit = amount.resolve(&turn.gained);
        for (k, share) in hits.iter().enumerate().take(turn.foes.count) {
            if *share > 0.0 {
                let view = &step.picture.view[turn.foes.first + k];
                let raw = hit.on(view.max_health, view.health) * share * times;
                strike(step, turn, k, kind, raw, attack);
            }
        }
    }
}
