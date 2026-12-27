//! The corrections no champion uses yet, applied to a recording so that they are known to work.

mod needs;

use gamedata::kit::{Ability, BoostStat, HitKind, Refunded, Slot, StateKind, Target, Timing, Trigger, Whom};
use serde_json::Value as Json;

use super::find::Sheet;
use super::fix::Fix;
use super::fixes;
use super::goes::{self, Goes};
use super::parts::Taken;
use super::piece::Piece;
use super::unlocks;
use super::values::{Gain, Num, Take};
use crate::game::Records;
use crate::{sheet, strings::Strings};

fn fixture(name: &str) -> Json {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The keys of Darius once `write` went over them.
fn darius(write: impl FnOnce(&mut Sheet)) -> Vec<Ability> {
    let strings = Strings::from_table(&fixture("lol.stringtable.json"));
    let file = fixture("characters/darius.bin.json");
    let records = Records::read("darius", &file).unwrap_or_else(|| panic!("no record"));
    let slots = [Slot::Q, Slot::W, Slot::E, Slot::R].into_iter().zip(records.slots());
    let mut abilities: Vec<_> =
        slots.map(|(slot, spell)| sheet::ability(&records, &strings, spell, slot, None)).collect();
    write(&mut Sheet { records, abilities: &mut abilities });
    abilities
}

fn all(sheet: &mut Sheet, fixes: impl IntoIterator<Item = Fix>) {
    for fix in fixes {
        fixes::apply(sheet, fix).unwrap_or_else(|why| panic!("{fix:?}: {why}"));
    }
}

#[test]
fn each_correction_writes_what_it_says() {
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
    let abilities = darius(|sheet| all(sheet, fixes));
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
    let abilities = darius(|sheet| all(sheet, fixes));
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
    darius(|sheet| {
        for fix in [Fix::ShieldLasts("Q", Num::Said(2)), Fix::LandsOn(&["DariusNoSuchKey"], Target::Area)] {
            assert!(fixes::apply(sheet, fix).is_err(), "{fix:?}");
        }
    });
}

#[test]
fn ground_hurts_for_as_long_as_it_takes_to_walk_across_it() {
    let keys = darius(|sheet| {
        all(
            sheet,
            [Fix::Reaches("Q", Num::Said(190)), Fix::Every("Q", "BladeDamage", Num::Said(1), Some(Num::Said(10)))],
        );
        // Nothing to walk out of without a width.
        sheet.abilities[0].width = None;
        assert!(fixes::apply(sheet, Fix::Ground("Q", Num::Said(0))).is_err());
        sheet.abilities[0].width = Some(190.0);
        fixes::apply(sheet, Fix::Ground("Q", Num::Said(2))).unwrap_or_else(|why| panic!("{why}"));
    });
    assert_eq!(keys[0].range, Some(190.0));
    // 380 units at 380 a second, and what burns on for the two after.
    let blade = keys[0].hits.iter().find(|hit| hit.source == "BladeDamage").expect("the blade");
    let Timing::Over(seconds) = &blade.timing else { panic!("{:?}", blade.timing) };
    assert_eq!(seconds.value(1, 1, &|_| 0.0), 3.0);
}

#[test]
fn a_part_of_what_takes_its_time_can_land_at_once() {
    let whole = darius(|_| {});
    let split = darius(|sheet| {
        all(
            sheet,
            [Fix::Over("Q", "BladeDamage", Num::Said(4)), Fix::PartAtOnce("Q", "BladeDamage", Num::Hundredths(25))],
        );
    });
    let blades = |keys: &[Ability]| -> Vec<(bool, f64)> {
        let blades = keys[0].hits.iter().filter(|hit| hit.source == "BladeDamage");
        blades.map(|hit| (hit.timing == Timing::Instant, hit.formula.value(1, 1, &|_| 0.0))).collect()
    };
    let all = blades(&whole)[0].1;
    assert!(all > 0.0);
    assert_eq!(blades(&split), [(false, all * 0.75), (true, all * 0.25)]);
}

#[test]
fn a_state_a_team_shares_is_one_of_those_it_can_share() {
    let keys = darius(|sheet| {
        goes::apply(sheet, Goes::Shared("R", "Airborne")).unwrap_or_else(|why| panic!("{why}"));
        assert!(goes::apply(sheet, Goes::Shared("R", "Sleepy")).is_err());
    });
    assert_eq!(keys[3].whom("Airborne"), Whom::Team);
}

#[test]
fn a_guard_a_channel_and_what_goes_on_after_its_cast_are_written() {
    let keys = darius(|sheet| {
        let near = Fix::OnlyNear { at: "Q", within: Num::Said(200), seconds: Num::Said(4) };
        all(sheet, [near, Fix::Channeled("W"), Fix::ChannelsOn("R", Num::Said(3))]);
    });
    let guard = keys[0].states.iter().find(|state| state.kind == StateKind::Shrouded).expect("a guard");
    assert_eq!(guard.within, Some(200.0));
    let held = |key: usize| keys[key].channel.map(|channel| (channel.walks, channel.breaks, channel.after));
    assert_eq!([held(1), held(2), held(3)], [Some((false, true, None)), None, Some((false, true, Some(3.0)))]);
}

#[test]
fn what_weakens_cannot_be_written_the_wrong_way_round() {
    let weaken = |sheet: &mut Sheet, value| {
        let takes: &'static [Gain] = Box::leak(Box::new([Gain { at: "E", stat: BoostStat::Armor, value, less: None }]));
        unlocks::build(sheet, &mut Taken::default(), Piece::Weaken { slot: Slot::E, seconds: Num::Said(4), takes })
    };
    darius(|sheet| {
        assert!(weaken(sheet, "PassivePercentArmorPen").is_ok(), "that much is taken");
        assert!(weaken(sheet, "PassivePercentArmorPen*-1").is_err(), "that much would be given");
    });
}
