//! The summoner spells there are to choose from.

use advisor::Lane;

use super::{FLASH, SMITE, TELEPORT};
use crate::tested::Allowed;

/// Cleanse, Exhaust, Ghost, Heal, Teleport, Ignite and Barrier.
const OTHERS: [u32; 7] = [1, 3, 6, 7, TELEPORT, 14, 21];

/// Each of `first` with each of `second`, no two of them twice.
fn paired(first: &[u32], second: &[u32]) -> Vec<Vec<u32>> {
    let mut out: Vec<Vec<u32>> = Vec::new();
    for &one in first {
        for &other in second {
            if one != other && !out.contains(&vec![other, one]) {
                out.push(vec![one, other]);
            }
        }
    }
    out
}

/// Flash and what the lane takes beside it or, for a champion nobody plays with Flash, two others.
pub(crate) fn pairs(lane: Lane, allowed: &Allowed) -> Vec<Vec<u32>> {
    let mut tried = OTHERS.to_vec();
    tried.retain(|&id| allowed.spell(id));
    let beside = match lane {
        Lane::Jungle => vec![SMITE],
        _ if tried.is_empty() => OTHERS.to_vec(),
        _ => tried.clone(),
    };
    let without_flash = paired(&tried, &beside);
    if allowed.spell(FLASH) || without_flash.is_empty() {
        return paired(&[FLASH], &beside);
    }
    without_flash
}
