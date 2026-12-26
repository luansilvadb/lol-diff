//! What must be true of any match. Each effect is measured alone: the same item with and without
//! it, in two matches that differ only in what the effect is for.

mod common;

use coach::Seat;
use common::compare::{allies, alone, altered, finished, holds, me, next_to_the_rest};
use common::{holding, midgame, played, team, world, Draw, World};
use gamedata::gear::{Effect, GearStat, ItemSheet, On};
use gamedata::kit::BoostStat;
use gamedata::{Champion, DamageType};

/// Without optimisation a draw takes several times as long.
const DRAWS: usize = if cfg!(debug_assertions) { 12 } else { 24 };

#[test]
fn armor_is_worth_more_against_attack_damage() {
    let Some(world) = world() else { return };
    let mut armored: Vec<(f64, u32)> = finished(world)
        .map(|item| {
            (
                item.stats.get(&GearStat::Armor).copied().unwrap_or(0.0),
                item.id,
            )
        })
        .collect();
    armored.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let armored: Vec<u32> = armored.iter().take(3).map(|(_, id)| *id).collect();
    // Health and the rest of such an item are good against anyone.
    let other = altered(world, |item| {
        item.stats.remove(&GearStat::Armor);
    });
    let mut draw = Draw::new(11);
    let drawn: Vec<(String, f64, f64)> = (0..DRAWS)
        .map(|_| {
            let me = me(world, &mut draw, |_| true);
            let mine = allies(world, &mut draw, &me);
            let mut against = |kind: DamageType| {
                let enemies = team(world, &mut draw, |c| c.damage_type == kind);
                let known = midgame(me.clone(), mine.clone(), enemies);
                alone(world, &other, &known, &armored)
            };
            let (there, here) = (against(DamageType::Ad), against(DamageType::Ap));
            (me.champion.clone().unwrap_or_default(), there, here)
        })
        .collect();
    holds("armor", &drawn);
}

#[test]
fn cutting_heals_is_worth_more_against_who_heals() {
    let Some(world) = world() else { return };
    let wounds = |e: &Effect| matches!(e, Effect::Grievous { .. });
    let ids: Vec<u32> = finished(world)
        .filter(|item| item.pieces.iter().any(|p| p.effects.iter().any(wounds)))
        .map(|item| item.id)
        .collect();
    assert!(!ids.is_empty(), "no item cuts heals");
    let other = altered(world, |item| {
        let pieces = item.pieces.iter_mut();
        pieces.for_each(|piece| piece.effects.retain(|e| !wounds(e)));
    });
    let heals = |c: &Champion| c.traits.get("heal").copied().unwrap_or(0.0);
    let mut draw = Draw::new(23);
    let drawn: Vec<(String, f64, f64)> = (0..DRAWS)
        .map(|_| {
            let me = me(world, &mut draw, |_| true);
            let mine = allies(world, &mut draw, &me);
            let mut against = |keep: &dyn Fn(&Champion) -> bool| {
                let enemies = team(world, &mut draw, keep);
                let known = midgame(me.clone(), mine.clone(), enemies);
                alone(world, &other, &known, &ids)
            };
            let there = against(&|c| heals(c) >= 1.0);
            let here = against(&|c| heals(c) == 0.0);
            (me.champion.clone().unwrap_or_default(), there, here)
        })
        .collect();
    holds("cutting heals", &drawn);
}

#[test]
fn penetration_is_worth_more_against_resistance() {
    let Some(world) = world() else { return };
    let stat = GearStat::ArmorPenPercent;
    let ids: Vec<u32> = finished(world)
        .filter(|item| item.stats.contains_key(&stat))
        .map(|item| item.id)
        .collect();
    assert!(!ids.is_empty(), "no item pierces armor");
    let other = altered(world, |item| {
        item.stats.remove(&stat);
    });
    let mut walls: Vec<&ItemSheet> = finished(world).collect();
    walls.sort_by(|a, b| {
        let armor = |i: &ItemSheet| i.stats.get(&GearStat::Armor).copied().unwrap_or(0.0);
        armor(b).total_cmp(&armor(a)).then(a.id.cmp(&b.id))
    });
    let walls: Vec<u32> = walls.iter().take(2).map(|item| item.id).collect();
    let mut draw = Draw::new(37);
    let drawn: Vec<(String, f64, f64)> = (0..DRAWS)
        .map(|_| {
            let me = me(world, &mut draw, |c| c.damage_type == DamageType::Ad);
            let mine = allies(world, &mut draw, &me);
            let enemies = team(world, &mut draw, |_| true);
            let against = |held: &[u32]| {
                let mut enemies = enemies.clone();
                enemies.iter_mut().for_each(|e| e.items = holding(held));
                let known = midgame(me.clone(), mine.clone(), enemies);
                next_to_the_rest(world, &other, &known, &ids)
            };
            let who = me.champion.clone().unwrap_or_default();
            (who, against(&walls), against(&[]))
        })
        .collect();
    holds("penetration", &drawn);
}

/// Items whose help to allies is of this kind.
fn aids(world: &World, kind: impl Fn(&Effect) -> bool) -> Vec<u32> {
    let helps = |item: &&ItemSheet| {
        let aid = item.pieces.iter();
        let aid = aid.filter(|p| matches!(p.on, On::Ally | On::OwnerAndAlly));
        aid.flat_map(|p| &p.effects).any(&kind)
    };
    let ids: Vec<u32> = finished(world).filter(helps).map(|item| item.id).collect();
    assert!(!ids.is_empty(), "no item helps allies like that");
    ids
}

/// The dearest items that give this: whoever holds them lives off it.
fn arms(world: &World, stat: GearStat) -> Vec<u32> {
    let plain = |item: &&ItemSheet| !item.stats.contains_key(&GearStat::Health);
    let mut all: Vec<&ItemSheet> = finished(world)
        .filter(|item| item.stats.contains_key(&stat))
        .filter(plain)
        .collect();
    all.sort_by_key(|item| (std::cmp::Reverse(item.price), item.id));
    all.iter().take(3).map(|item| item.id).collect()
}

/// Pace of attack is for who attacks and ability power for who casts. The same ally is once the
/// one and once the other, with as much gold in arms, so my team is about as strong either way.
#[test]
fn help_is_worth_more_to_an_ally_who_can_use_it() {
    let Some(world) = world() else { return };
    let pace =
        |e: &Effect| matches!(e, Effect::Boost(boost) if boost.stat == BoostStat::AttackSpeed);
    let power =
        |e: &Effect| matches!(e, Effect::Grant(grant) if grant.stat == GearStat::AbilityPower);
    let ids = [aids(world, pace), aids(world, power)];
    // Without the ally's part of it: what the owner gets too stays.
    let other = altered(world, |item| {
        item.pieces.retain(|p| p.on != On::Ally);
        let shared = item.pieces.iter_mut();
        let shared = shared.filter(|p| p.on == On::OwnerAndAlly);
        shared.for_each(|p| p.on = On::Owner);
    });
    let first = |tag: &'static str| move |c: &Champion| c.tags.first().is_some_and(|t| t == tag);
    let shooters = played(world, "BOTTOM", first("Marksman"));
    let mages = played(world, "MIDDLE", first("Mage"));
    let (shots, spells) = (
        arms(world, GearStat::CritChance),
        arms(world, GearStat::AbilityPower),
    );
    let mut draw = Draw::new(41);
    let one = |_| {
        let me = team(world, &mut draw, |_| true).swap_remove(4);
        let mine = allies(world, &mut draw, &me);
        let enemies = team(world, &mut draw, |_| true);
        let mut beside = |all: &[String], held: &[u32]| {
            let mut mine = mine.clone();
            let bottom = |seat: &&mut Seat| seat.lane == Some(coach::Lane::Bottom);
            for seat in mine.iter_mut().filter(bottom) {
                seat.champion = Some(draw.from(all).clone());
                seat.items = holding(held);
            }
            let known = midgame(me.clone(), mine, enemies.clone());
            ids.each_ref().map(|ids| alone(world, &other, &known, ids))
        };
        let [fast, wasted] = beside(&shooters, &shots);
        // Whoever neither heals nor shields never sets them off.
        if fast.max(wasted) < 0.1 {
            return None;
        }
        let [slow, strong] = beside(&mages, &spells);
        let who = me.champion.unwrap_or_default();
        Some((who, fast + strong, slow + wasted))
    };
    let drawn: Vec<(String, f64, f64)> = (0..4 * DRAWS).filter_map(one).take(DRAWS).collect();
    assert_eq!(drawn.len(), DRAWS);
    // Which shooter and which mage come out weighs as much as what is asked here: it holds for most
    // and by far on the whole, not for five in six.
    let right = drawn.iter().filter(|one| one.1 > one.2).count();
    let there: f64 = drawn.iter().map(|one| one.1).sum();
    let here: f64 = drawn.iter().map(|one| one.2).sum();
    println!("help: {right} right, {there:.2} where it is of use and {here:.2} where not");
    assert!(there > 1.15 * here && 2 * right > DRAWS, "{drawn:?}");
}
