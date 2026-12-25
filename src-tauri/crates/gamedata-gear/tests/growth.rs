//! What builds up over a match, what turns into what, and what cannot be held together.

mod common;

use common::{at, close, item, piece, stat};
use gamedata::gear::{Category, Effect, GearStat, Trigger, UtilityKind};

#[test]
fn a_tear_item_stacks_by_charges_and_turns_into_another() {
    let manamune = item(3004);
    let manaflow = &manamune.growth[0];
    assert_eq!((manaflow.max, manaflow.becomes), (Some(360.0), Some(3042)));
    let charges = manaflow.charges.as_ref().expect("charges");
    assert_eq!((charges.max, charges.recharge[0]), (4, 8.0));
    assert!(manaflow.seconds_to_max.is_some_and(|s| s > 400.0));
    // Nothing of the grown item is already in the one bought.
    assert!(manamune.pieces.iter().all(|p| p.name != "Shock"));
    let grown = item(3042);
    assert_eq!((grown.category, grown.from.as_slice()), (Category::Transformed, &[3004][..]));
    assert!(grown.pieces.iter().any(|p| p.name == "Shock"));
}

#[test]
fn a_stat_converted_from_another() {
    let awe = piece(&item(3004).pieces, "Awe");
    let Effect::Convert(convert) = &awe.effects[0] else { panic!("{:?}", awe.effects) };
    assert_eq!(convert.to, GearStat::AttackDamage);
    close(at(&convert.amount, 1), 20.0);
}

#[test]
fn a_stat_multiplied() {
    let opus = piece(&item(3089).pieces, "Magical Opus");
    assert!(matches!(&opus.effects[0], Effect::Multiply(m) if m.share == 0.3));
}

#[test]
fn heartsteel_grows_health_as_it_hits() {
    let grown = &item(3084).growth[0];
    assert_eq!(grown.per_target_cooldown, Some(30.0));
    assert!(matches!(&grown.per_unit[0], Effect::Grant(g) if g.stat == GearStat::Health));
}

#[test]
fn the_support_quest_takes_time() {
    let atlas = item(3865);
    let quest = &atlas.growth[0];
    assert_eq!((quest.max, quest.becomes), (Some(400.0), Some(3866)));
    assert!(quest.seconds_to_max.is_some_and(|s| s > 250.0));
    assert!(atlas.utility.iter().any(|u| u.kind == UtilityKind::Gold));
    close(stat(&atlas.stats, GearStat::GoldPer10), 3.0);
}

#[test]
fn items_that_cannot_be_held_together_share_a_group() {
    let group = |id: u32| item(id).limits.iter().map(|l| l.group.as_str()).collect::<Vec<_>>();
    assert!(group(3053).contains(&"LifelineItems"));
    assert!(group(3004).contains(&"TearItems"));
    assert!(group(3036).contains(&"LastWhisper") && group(3071).contains(&"LastWhisper"));
}

#[test]
fn an_attack_trigger_is_not_an_always_one() {
    assert!(item(1043).pieces.iter().all(|p| p.trigger != Trigger::Always));
}
