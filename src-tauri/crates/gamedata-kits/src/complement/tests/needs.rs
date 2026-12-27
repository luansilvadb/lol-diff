//! What a part of an ability needs, written beside it.

use gamedata::kit::{BoostStat, Circumstance, ControlKind};

use super::{all, darius};
use crate::complement::fix::Fix;
use crate::complement::fixes;
use crate::complement::values::Gain;

#[test]
fn what_a_part_needs_is_written_beside_it() {
    let keys = darius(|sheet| {
        all(
            sheet,
            [
                Fix::HitNeeds("Q", "BladeDamage", Circumstance::Spot),
                Fix::HitLacks("Q", "HandleDamage", Circumstance::Spot),
                Fix::HitNeeds("Q", "BladeDamage", Circumstance::Low),
                Fix::HitNeeds("Q", "BladeDamage", Circumstance::Low),
                Fix::ControlNeeds("E", ControlKind::Slow, Circumstance::Far),
                Fix::ControlLacks("W", ControlKind::Slow, Circumstance::Wall),
                Fix::RaisesUpTo(Gain {
                    at: "E",
                    stat: BoostStat::ArmorPenPercent,
                    value: "PassivePercentArmorPen*2",
                    less: None,
                }),
                Fix::BoostNeeds("E", BoostStat::ArmorPenPercent, Circumstance::Stance),
            ],
        );
        for wrong in [
            Fix::HitNeeds("Q", "NoSuchDamage", Circumstance::Spot),
            Fix::ControlNeeds("Q", ControlKind::Sleep, Circumstance::Spot),
            Fix::BoostNeeds("Q", BoostStat::Armor, Circumstance::Spot),
        ] {
            assert!(fixes::apply(sheet, wrong).is_err(), "{wrong:?}");
        }
    });
    let of = |key: usize| -> Vec<(&str, Circumstance, bool)> {
        keys[key].depends.iter().map(|part| (part.what.as_str(), part.on, part.unless)).collect()
    };
    // Said twice, it is there once.
    let blade = [("BladeDamage", Circumstance::Spot, false), ("HandleDamage", Circumstance::Spot, true)];
    assert_eq!(of(0), [blade[0], blade[1], ("BladeDamage", Circumstance::Low, false)]);
    assert_eq!(of(1), [("Slow", Circumstance::Wall, true)]);
    assert_eq!(of(2), [("Slow", Circumstance::Far, false), ("ArmorPenPercent", Circumstance::Stance, false)]);
    let raised: Vec<bool> = keys[2].boosts.iter().map(|boost| boost.conditional).collect();
    assert_eq!(raised, [false, true]);
}
