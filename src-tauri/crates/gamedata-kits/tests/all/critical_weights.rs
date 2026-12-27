//! Critical strikes that multiply less than an attack's, or that one shot of several is sure of.

use gamedata::kit::{Factor, Slot, Stat};

use super::critical::{ability, kit};

#[test]
fn viego_damage_by_health_left_takes_seven_tenths_of_a_critical_strike() {
    let sheet = kit("viego");
    let hit = ability(&sheet, Slot::Q).hits.iter().find(|hit| hit.source == "TotalPercentHealthOnHit");
    let found = hit.expect("on hit").formula.value(5, 18, &|factor| match factor {
        Factor::Stat(of) if of.stat == Stat::CurrentHealth => 1000.0,
        Factor::Stat(of) if of.stat == Stat::CritChance => 1.0,
        Factor::Stat(of) if of.stat == Stat::CritDamage => 2.0,
        _ => 0.0,
    });
    // 6% of 1000 at rank 5, and with a sure strike of double damage seven tenths of it more.
    assert!((found - 60.0 * 1.7).abs() < 0.01, "{found}");
}

#[test]
fn jhin_fourth_shot_of_the_curtain_is_a_sure_critical_strike_items_and_all() {
    let sheet = kit("jhin");
    // The one hit beside the four shots is what the strike adds to the last of them.
    let shots = ability(&sheet, Slot::R).hits.iter().filter(|hit| hit.source == "DamageCalc");
    let more = shots.rev().find(|hit| hit.count == 1.0).expect("what the strike adds");
    let adds = |crit_damage: f64| {
        more.formula.value(3, 18, &|factor| match factor {
            Factor::Stat(of) if of.stat == Stat::CritDamage => crit_damage,
            Factor::Stat(of) if of.stat == Stat::AttackDamage => 200.0,
            _ => 0.0,
        })
    };
    // 192 + 25% of 200 AD is 242 a shot. His own strikes keep 75% of the multiplier, this one all of
    // it: 200% with no item (1.5 is 2 x 0.75) and 230% with 30% more (1.725 is 2.3 x 0.75).
    assert!((adds(1.5) - 242.0).abs() < 0.01, "{}", adds(1.5));
    assert!((adds(1.725) - 242.0 * 1.3).abs() < 0.01, "{}", adds(1.725));
}
