//! The items 27.1 (17.1 in the game's files) remade, against its own texts at levels 11, 16 and 18.

mod common;

use common::{at, changed_item, close, piece};
use gamedata::gear::{Condition, Effect, GearStat, GrowthEvent, ItemSheet, Piece, RampBy, Trigger};
use gamedata::kit::{ControlKind, Formula, HitKind};

const LEVELS: [u8; 3] = [11, 16, 18];

fn new(id: u32) -> ItemSheet {
    changed_item("17.1", id)
}

fn granted(piece: &Piece, stat: GearStat) -> Formula {
    let found = piece.effects.iter().find_map(|effect| match effect {
        Effect::Grant(grant) if grant.stat == stat => Some(grant.amount.clone()),
        _ => None,
    });
    found.expect("a grant")
}

fn levels(formula: &Formula, expected: [f64; 3]) {
    LEVELS.into_iter().zip(expected).for_each(|(level, value)| close(at(formula, level), value));
}

#[test]
fn slay_counts_takedowns_up_to_the_same_six_percent_in_both_patches() {
    let (old, new) = (changed_item("16.24", 3008), new(3008));
    let per_unit = |growth: &gamedata::gear::Growth| {
        let Effect::Grant(grant) = &growth.per_unit[0] else { panic!("{:?}", growth.per_unit) };
        assert_eq!((grant.stat, growth.sources[0].event), (GearStat::Omnivamp, GrowthEvent::Takedown));
        at(&grant.amount, 1)
    };
    let [old, melee] = [&old.growth[0], &new.growth[0]];
    assert_eq!((per_unit(old), old.max), (0.006, Some(10.0)));
    assert_eq!((per_unit(melee), melee.max), (0.006, Some(10.0)));
    assert!(old.ranged.is_none());
    // "0.4% for ranged owners", up to the same 6%.
    let ranged = melee.ranged.as_ref().expect("a ranged owner's");
    close(per_unit(ranged), 0.004002);
    assert_eq!(ranged.max, Some(15.0));
    assert!(new.unresolved.is_empty() && new.review.is_empty());
}

#[test]
fn lifebloom_crown_gives_power_while_healthy_and_shields_of_what_overheals() {
    let crown = new(3150);
    let vitality = piece(&crown.pieces, "Boundless Vitality");
    assert_eq!(vitality.conditions, [Condition::OwnerAbove(0.7)]);
    levels(&granted(vitality, GearStat::AbilityPower), [25.0, 40.0, 40.0]);
    let Effect::Overheal { cap } = &piece(&crown.pieces, "The Spring Court").effects[0] else { panic!("a shield") };
    // Two faeries of 100 at 11, four from 15 on.
    levels(cap, [200.0, 400.0, 400.0]);
    assert!(crown.unresolved.is_empty(), "{:?}", crown.unresolved);
}

#[test]
fn gravescourge_sends_two_wraiths_that_slow() {
    let scourge = new(3151);
    let hunt = piece(&scourge.pieces, "Wraithcaller");
    assert!(hunt.active && hunt.trigger == Trigger::Active && hunt.range == Some(3600.0));
    close(at(hunt.cooldown.as_ref().expect("a cooldown"), 1), 90.0);
    close(at(hunt.targets.as_ref().expect("a count"), 1), 2.0);
    let Effect::Control(slow) = &hunt.effects[0] else { panic!("{:?}", hunt.effects) };
    assert_eq!(slow.kind, ControlKind::Slow);
    close(at(slow.strength.as_ref().expect("a strength"), 1), 0.35);
    close(at(&slow.duration, 1), 1.0);
    close(at(slow.longest.as_ref().expect("the longest"), 1), 4.0);
    assert!(scourge.unresolved.is_empty(), "{:?}", scourge.unresolved);
}

#[test]
fn terminus_strikes_in_turns_and_pierces_up_to_thirty_percent() {
    let turns = new(3302).pieces;
    let strikes: Vec<_> = turns[0]
        .effects
        .iter()
        .map(|effect| match effect {
            Effect::Hit(hit) => (hit.kind, at(&hit.formula, 18) * hit.count, hit.on_hit),
            other => panic!("{other:?}"),
        })
        .collect();
    // 40 of one kind on every other attack.
    assert_eq!(strikes, [(HitKind::Physical, 20.0, true), (HitKind::Magic, 20.0, true)]);
    for (owner, max, each) in [(false, 2, 0.15), (true, 3, 0.10005)] {
        let Effect::Stacking(stacks) = &turns[1].for_owner(owner).effects[0] else { panic!("stacks") };
        assert_eq!((stacks.max, stacks.seconds), (max, Some(5.0)));
        for stat in [GearStat::ArmorPenPercent, GearStat::MagicPenPercent] {
            let given = Piece { effects: stacks.per_stack.clone(), ..Piece::default() };
            close(at(&granted(&given, stat), 18), each);
        }
    }
}

#[test]
fn horizon_focus_is_read_though_its_numbers_changed_name() {
    let (old, new) = (changed_item("16.24", 4628), new(4628));
    let marks = |sheet: &ItemSheet| {
        let focus = piece(&sheet.pieces, "Focus");
        let Effect::Mark(mark) = &focus.effects[0] else { panic!("{:?}", focus.effects) };
        (mark.seconds, focus.radius, at(focus.cooldown.as_ref().expect("a cooldown"), 1))
    };
    assert_eq!(marks(&old), (Some(3.0), Some(1400.0), 30.0));
    assert_eq!(marks(&new), (Some(2.0), Some(1000.0), 30.0));
    // Nobody has to notice by the numbers: the sheet says what it did.
    assert!(old.review.is_empty() && new.review.len() == 2, "{:?}", new.review);
}

#[test]
fn riftmaker_grows_with_every_second_and_no_cap() {
    let infinity = piece(&new(4633).pieces, "Infinity").clone();
    let Effect::Amplify(more) = &infinity.effects[0] else { panic!("{:?}", infinity.effects) };
    let ramp = more.ramp.expect("a ramp");
    assert_eq!((ramp.by, ramp.from, ramp.least), (RampBy::CombatSeconds, 0.0, 0.0));
    close(at(&more.amount, 18) / ramp.to, 0.007);
    assert!(ramp.to >= 30.0);
}

#[test]
fn serpents_fang_leaves_shields_two_thirds_of_what_they_hold() {
    let fang = new(6695);
    let crack = piece(&fang.pieces, "Crack the Shell");
    let holds = |ranged: bool| match &crack.for_owner(ranged).effects[0] {
        Effect::ShieldBreak { amount, .. } => 1.0 - at(amount, 18),
        other => panic!("{other:?}"),
    };
    // 50% more damage to it, 35% from a ranged owner.
    close(holds(false), 1.0 / 1.5);
    close(holds(true), 1.0 / 1.35);
    assert_eq!(fang.unresolved.len(), 1, "the healing has no word");
}
