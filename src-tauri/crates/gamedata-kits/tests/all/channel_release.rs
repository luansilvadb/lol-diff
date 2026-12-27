use gamedata::kit::{Mechanic, Slot, Timing};

use super::common::{ability, at, hit, kit};

#[test]
fn nunu_ultimate_accumulates_damage_while_it_channels() {
    let nunu = kit("nunu");
    let ultimate = ability(&nunu, Slot::R);
    let damage = hit(ultimate, "MaximumDamage");
    let Timing::Over(seconds) = &damage.timing else {
        panic!("Nunu R damage must build over its channel: {:?}", damage.timing);
    };
    assert!((at(seconds, 3, 11) - 3.0).abs() < 0.01);
    assert!(nunu.mechanics.iter().any(|mechanic| matches!(
        mechanic,
        Mechanic::RapidFire { slot: Slot::R, per_second, total: None, seconds, .. }
            if (*seconds - 3.0).abs() < 0.01 && (per_second * seconds - 1.0).abs() < 0.01
    )));
    assert!(!nunu.mechanics.iter().any(|mechanic| matches!(
        mechanic,
        Mechanic::Later { slot: Slot::R, hits, .. }
            if hits.iter().any(|hit| hit.source == "MaximumDamage")
    )));
}
