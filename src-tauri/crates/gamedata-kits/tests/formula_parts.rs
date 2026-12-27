//! Every kind of part the game builds its formulas with, through a champion that uses it.

mod common;

use common::{ability, at, close, hit, kit};
use gamedata::kit::{Factor, Mechanic, Slot, Stat};

#[test]
fn data_values_and_stat_coefficients_by_rank() {
    let kalista = kit("kalista");
    let spear = hit(ability(&kalista, Slot::Q), "TotalDamage");
    // 10 to 270 + 105% AD.
    close(at(&spear.formula, 1, 1), 10.0 + 1.05 * 150.0);
    close(at(&spear.formula, 5, 18), 270.0 + 1.05 * 150.0);
}

#[test]
fn a_curve_over_the_champions_level() {
    let irelia = kit("irelia");
    let Some(blades) = irelia.mechanics.iter().find_map(|m| match m {
        Mechanic::AtMaxStacks { hits, .. } => hits.iter().find(|h| h.source == "OnHitBonus"),
        _ => None,
    }) else {
        panic!("{:?}", irelia.mechanics);
    };
    close(at(&blades.formula, 1, 1), 10.0 + 0.2 * 50.0);
    close(at(&blades.formula, 1, 18), 61.0 + 0.2 * 50.0);
}

#[test]
fn health_of_the_target() {
    let jarvan = kit("jarvaniv");
    // Once per target every few seconds: a piece of its own, not every attack.
    assert!(ability(&jarvan, Slot::P).hits.is_empty());
    let passive = jarvan.mechanics.iter().find(|mechanic| matches!(mechanic, Mechanic::OnCooldown { .. }));
    let Some(Mechanic::OnCooldown { hits, cooldown, .. }) = passive else {
        panic!("{:?}", jarvan.mechanics);
    };
    let Some(cadence) = hits.iter().find(|h| h.source == "TooltipCurrentHealthDamage*100") else {
        panic!("{hits:?}");
    };
    let of_target = |f: &Factor| matches!(f, Factor::Stat(s) if s.target && s.stat == Stat::CurrentHealth);
    assert!(cadence.formula.terms.iter().any(|t| t.factors.iter().any(of_target)));
    close(at(&cadence.formula, 1, 1), 0.08 * 2000.0);
    close(at(cooldown, 1, 1), 6.0);
}

#[test]
fn a_cooldown_kept_in_a_data_value() {
    let tahm = kit("tahmkench");
    // Its cooldown is 0 in the record and lives in a data value.
    assert_eq!(ability(&tahm, Slot::R).cooldown, vec![120.0, 100.0, 80.0]);
}

#[test]
fn a_value_borrowed_from_another_spell() {
    let elise = kit("elise");
    let bite = hit(ability(&elise, Slot::P), "spell.EliseR:PassiveTotalDamage");
    close(at(&bite.formula, 1, 1), 14.0 + 0.15 * 100.0);
}

#[test]
fn breakpoints_named_by_data_values() {
    let zaahen = kit("zaahen");
    let Some(health) = zaahen.mechanics.iter().find_map(|m| match m {
        Mechanic::Revive { health, .. } => Some(health),
        _ => None,
    }) else {
        panic!("{:?}", zaahen.mechanics);
    };
    close(at(health, 1, 1), 0.3 * 2000.0);
    close(at(health, 1, 18), 0.75 * 2000.0);
}

#[test]
fn a_sheet_survives_json() {
    for champion in ["kalista", "urgot", "diana", "jhin"] {
        let sheet = kit(champion);
        let text = serde_json::to_string(&sheet).expect("a sheet is plain data");
        assert_eq!(serde_json::from_str::<gamedata::kit::Kit>(&text).expect("read back"), sheet);
    }
}
