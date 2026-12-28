//! Readings that once came out plausible and wrong, each on the record that showed it.

mod common;

use common::{ability, at, close, hit, kit};
use gamedata::kit::{HitKind, Mechanic, Slot, When};
use gamedata_kits::coverage;

#[test]
fn a_percentage_never_passes_for_a_flat_number() {
    let hecarim = kit("hecarim");
    let spirit = ability(&hecarim, Slot::W);
    assert!(spirit.hits.iter().all(|h| h.kind != HitKind::Heal), "25% of damage is not 25 health");
    assert!(spirit.unresolved.iter().any(|u| u.what == "Heal LeechAmount"), "{:?}", spirit.unresolved);
}

#[test]
fn a_percentage_of_missing_health_is_a_share_and_not_more_base_damage() {
    let belveth = kit("belveth");
    // The burst of R goes off by itself after a takedown, so the sheet keeps it with that.
    let burst = belveth.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::OnCooldown { hits, .. } => hits.iter().find(|hit| hit.source == "TotalExplosionDamage"),
        _ => None,
    });
    let burst = burst.expect("the burst");
    // 150 + 100% AP x 1.5 + 20% of the 2000 health the target is missing.
    close(at(&burst.formula, 1, 6), 150.0 + 1.5 * 100.0 + 0.2 * 2000.0);
}

#[test]
fn both_ends_of_a_range_share_what_is_named_after_it() {
    let kled = kit("kled");
    let charge = ability(&kled, Slot::R);
    let (low, high) = (hit(charge, "MinimumDamageTooltip"), hit(charge, "MaximumChargeDamage"));
    assert_eq!((low.when, high.when), (When::Always, When::AtBest));
    assert!(at(&low.formula, 1, 6) < at(&high.formula, 1, 6));
    assert!(at(&low.formula, 1, 6) > 50.0, "a share of 2000 health, not a flat 4");
}

#[test]
fn numbers_against_monsters_are_left_out() {
    let nunu = kit("nunu");
    let bite = ability(&nunu, Slot::Q);
    assert!(bite.hits.iter().all(|h| !h.source.contains("Monster")), "{:?}", bite.hits);
}

#[test]
fn a_count_that_grows_with_the_rank_stays_in_the_formula() {
    let fortune = kit("missfortune");
    let waves = hit(ability(&fortune, Slot::R), "PhysicalDamagePerWave");
    let one = |base: f64| base + 0.6 * 150.0 + 0.25 * 100.0;
    assert_eq!(waves.count, 1.0);
    close(at(&waves.formula, 1, 6), 14.0 * one(20.0));
    close(at(&waves.formula, 3, 16), 18.0 * one(40.0));
}

#[test]
fn each_recast_of_the_blade_grows_by_the_same_step() {
    let aatrox = kit("aatrox");
    let slashes: Vec<f64> =
        ability(&aatrox, Slot::Q).hits.iter().filter(|h| h.source == "QDamage").map(|h| at(&h.formula, 1, 1)).collect();
    let [first, second, third] = slashes[..] else {
        panic!("three casts, not {slashes:?}");
    };
    close(second, first * 1.25);
    close(third, first * 1.5);
}

#[test]
fn coverage_counts_abilities_and_says_what_is_missing() {
    let report = coverage(&[kit("lux"), kit("hecarim")]);
    assert_eq!(report.champions, 2);
    assert!(report.with_damage > 0 && report.with_shield > 0 && report.with_control > 0);
    let missing: Vec<&String> = report.unresolved.values().flatten().collect();
    assert!(missing.iter().any(|m| m.starts_with("hecarim W")), "{missing:?}");
}
