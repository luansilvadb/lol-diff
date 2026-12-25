//! Puts a bundle of a payload on the fight: the damage, then whatever else it leaves on the enemies
//! hit, around the caster, on the caster and on allies.

use super::aid::to_allies;
use super::blow::Blow;
use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::put::put;
use super::step::Step;
use crate::model::cast::Allies;
use crate::model::parcel::Parcel;
use crate::model::payload::{Bundle, Reach};
use crate::outcome::Source;

/// How much of a bundle arrives: `uses` of it for the caster's side, `on[k]` of them on enemy `k`.
#[derive(Clone, Copy)]
pub(crate) struct Dose {
    pub uses: f64,
    pub on: [f64; MAX_SIDE],
    /// The damage this very use sent out, which some heals are a share of.
    pub dealt: f64,
}

/// The damage of a bundle, on the enemies hit and around.
pub(crate) fn strikes<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    bundle: &Bundle,
    on: &[f64; MAX_SIDE],
    blow: Blow,
    by: Source,
) {
    step.volley(i, &bundle.damage, on, blow, by);
    for wide in &bundle.wide {
        let there = reach(step, i, wide.reach, on);
        step.volley(i, &wide.damage, &there, blow.staying(), by);
    }
}

/// Where something with its own reach lands, for a use that landed `on` whom it was aimed at.
pub(crate) fn reach<L: Ledger>(
    step: &Step<L>,
    i: usize,
    reach: Reach,
    on: &[f64; MAX_SIDE],
) -> [f64; MAX_SIDE] {
    let aim = &step.aim[i];
    let uses: f64 = on.iter().sum();
    let crowd = step.roster.crowd;
    let mut there = [0.0; MAX_SIDE];
    if uses <= 0.0 {
        return there;
    }
    // Those who cannot be targeted draw no share.
    let present = |k: usize| (4.0 * aim.share[k]).min(1.0);
    match reach {
        Reach::Around(radius) => {
            for (k, slot) in there.iter_mut().enumerate().take(aim.count) {
                // Whoever took the use itself is there; the others may not be.
                let own = (on[k] / uses).min(1.0);
                let there = own + (1.0 - own) * crowd;
                *slot = uses * aim.reach(k, radius) * present(k) * there;
            }
        }
        Reach::Splash(targets) => {
            let mut total = 0.0;
            for (k, slot) in there.iter_mut().enumerate().take(aim.count) {
                *slot = (1.0 - on[k] / uses).max(0.0) * present(k);
                total += *slot;
            }
            if total > 0.0 {
                let each = uses * crowd * targets.min(total) / total;
                there.iter_mut().for_each(|slot| *slot *= each);
            }
        }
    }
    there
}

/// Everything but the damage, which the caller sends first to know what was dealt.
pub(crate) fn gifts<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    bundle: &Bundle,
    pick: Option<Allies>,
    by: Source,
    dose: Dose,
) {
    if !bundle.foe.is_empty() {
        foes(step, i, &bundle.foe, by, &dose.on);
    }
    for wide in bundle.wide.iter().filter(|w| !w.parcel.is_empty()) {
        let there = reach(step, i, wide.reach, &dose.on);
        foes(step, i, &wide.parcel, by, &there);
    }
    if dose.uses <= 0.0 {
        return;
    }
    if !bundle.own.is_empty() {
        put(step, i, i, &bundle.own, by, (dose.uses, dose.dealt, 1.0));
    }
    if let Some(pick) = pick {
        if !bundle.ally.is_empty() {
            to_allies(step, i, &bundle.ally, pick, by, (dose.uses, dose.dealt));
        }
    }
}

fn foes<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    by: Source,
    on: &[f64; MAX_SIDE],
) {
    let aim = &step.aim[i];
    for (k, &times) in on.iter().enumerate().take(aim.count) {
        if times > 0.0 {
            put(step, i, aim.first + k, parcel, by, (times, 0.0, 1.0));
        }
    }
}
