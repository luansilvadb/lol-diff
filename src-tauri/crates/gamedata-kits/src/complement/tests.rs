//! The corrections no champion uses yet, applied to a recording so that they are known to work.

use gamedata::kit::{BoostStat, HitKind, Refunded, Slot, StateKind, Target, Timing, Trigger};
use serde_json::Value as Json;

use super::find::Sheet;
use super::fix::Fix;
use super::fixes;
use super::values::{Gain, Num, Take};
use crate::game::Records;
use crate::{sheet, strings::Strings};

fn fixture(name: &str) -> Json {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn each_correction_writes_what_it_says() {
    let strings = Strings::from_table(&fixture("lol.stringtable.json"));
    let file = fixture("characters/darius.bin.json");
    let records = Records::read("darius", &file).unwrap_or_else(|| panic!("no record"));
    let spells = records.slots();
    let mut abilities: Vec<_> = [Slot::Q, Slot::W, Slot::E, Slot::R]
        .into_iter()
        .zip(spells)
        .map(|(slot, spell)| sheet::ability(&records, &strings, spell, slot, None))
        .collect();
    let mut sheet = Sheet { records, abilities: &mut abilities };
    let speed = Gain { at: "E", stat: BoostStat::ArmorPenPercent, value: "PassivePercentArmorPen", less: None };
    let fixes = [
        Fix::Boost(speed, Some(Num::Said(4))),
        Fix::Per("E", BoostStat::ArmorPenPercent, Num::Said(2)),
        Fix::ConditionalBoost("E", BoostStat::ArmorPenPercent),
        Fix::State("E", StateKind::SlowImmune, Some(Num::Said(3))),
        Fix::Shred { at: "W", armor: Some("SlowPercent"), magic_resist: None, percent: true, seconds: Num::Said(5) },
        Fix::Refund {
            at: "W",
            on: Trigger::Takedown,
            what: Refunded::Itself,
            seconds: None,
            share: Some("PercentCDRefund*100"),
        },
        Fix::Empowers("W", Num::Said(1), None),
        Fix::TargetCooldown("R", "RRecastDuration"),
        Fix::Every("Q", "BladeDamage", Num::Said(1), Some(Num::Said(3))),
    ];
    for fix in fixes {
        fixes::apply(&mut sheet, fix).unwrap_or_else(|why| panic!("{fix:?}: {why}"));
    }
    let [q, w, e, r] = abilities.as_slice() else { panic!("four keys") };
    // One boost, not two: the same figure replaces the one read, now lasting and conditional.
    let pen: Vec<_> = e.boosts.iter().filter(|b| b.stat == BoostStat::ArmorPenPercent).collect();
    assert!(matches!(pen.as_slice(), [only] if only.duration.is_some()), "{pen:?}");
    assert!(e.states.iter().any(|s| s.kind == StateKind::SlowImmune));
    assert_eq!(w.shreds.len(), 1);
    assert_eq!(w.refunds.first().map(|r| r.on), Some(Trigger::Takedown));
    assert_eq!(w.empowered.map(|e| e.attacks), Some(1));
    assert!(!r.target_cooldown.is_empty());
    let blade = q.hits.iter().find(|h| h.source == "BladeDamage");
    assert!(matches!(blade.map(|h| &h.timing), Some(Timing::Every { .. })), "{blade:?}");
}

#[test]
fn a_hit_is_split_borrowed_and_given_the_attack() {
    let strings = Strings::from_table(&fixture("lol.stringtable.json"));
    let file = fixture("characters/darius.bin.json");
    let records = Records::read("darius", &file).unwrap_or_else(|| panic!("no record"));
    let slots = [Slot::Q, Slot::W, Slot::E, Slot::R].into_iter().zip(records.slots());
    let mut abilities: Vec<_> =
        slots.map(|(slot, spell)| sheet::ability(&records, &strings, spell, slot, None)).collect();
    let mut sheet = Sheet { records, abilities: &mut abilities };
    let blade = Take("Q", "BladeDamage");
    let share = Num::Percent("E", "PassivePercentArmorPen");
    let fixes = [
        Fix::SplitKind { at: "Q", value: "BladeDamage", share, kind: HitKind::True },
        Fix::AddPartOf { at: "R", of: blade, share: None, count: Num::Said(3), kind: Some(HitKind::Heal) },
        Fix::PlusCritAttack("R", "Damage"),
        Fix::DropRefunds("W"),
        Fix::WrittenRefund { at: "W", on: Trigger::Takedown, percent: 60 },
        Fix::LandsOn(&["Q"], Target::Single),
    ];
    for fix in fixes {
        fixes::apply(&mut sheet, fix).unwrap_or_else(|why| panic!("{fix:?}: {why}"));
    }
    let [q, w, _, r] = abilities.as_slice() else { panic!("four keys") };
    let kinds: Vec<_> = q.hits.iter().filter(|h| h.source == "BladeDamage").map(|h| h.kind).collect();
    assert_eq!(kinds, [HitKind::Physical, HitKind::True]);
    let healed = r.hits.iter().find(|h| h.kind == HitKind::Heal);
    assert!(healed.is_some_and(|h| h.count == 3.0 && h.source == "BladeDamage"), "{:?}", r.hits);
    assert!(r.hits.iter().any(|h| h.source == "Damage" && h.crit));
    assert_eq!((w.refunds.len(), q.target), (1, Target::Single));
}

#[test]
fn a_correction_that_finds_nothing_to_correct_says_so() {
    let strings = Strings::from_table(&fixture("lol.stringtable.json"));
    let file = fixture("characters/darius.bin.json");
    let records = Records::read("darius", &file).unwrap_or_else(|| panic!("no record"));
    let spell = records.slots()[0];
    let mut abilities = vec![sheet::ability(&records, &strings, spell, Slot::Q, None)];
    let mut sheet = Sheet { records, abilities: &mut abilities };
    for fix in [Fix::ShieldLasts("Q", Num::Said(2)), Fix::LandsOn(&["E"], Target::Area)] {
        assert!(fixes::apply(&mut sheet, fix).is_err(), "{fix:?}");
    }
}
