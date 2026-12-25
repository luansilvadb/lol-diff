//! What must be true of any match. Each effect is measured alone: the same item with and without
//! it, in two matches that differ only in what the effect is for.

mod common;

use coach::Seat;
use common::compare::{allies, alone, altered, finished, holds, me, mean};
use common::{holding, midgame, team, world, worth, Draw};
use gamedata::gear::{Effect, GearStat, ItemSheet, On};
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
                alone(world, &other, &known, &ids)
            };
            let who = me.champion.clone().unwrap_or_default();
            (who, against(&walls), against(&[]))
        })
        .collect();
    holds("penetration", &drawn);
}

// Not true yet, and not for this crate to mend: `combat` sends heals to whoever is hurt most, no
// matter how strong, and `fighters` turns the heals of abilities that can also harm (Nami's W,
// Senna's Q) into heals on oneself. Run it again once either changes.
#[test]
#[ignore = "waits for `combat` and `fighters`: see the comment above"]
fn helping_an_ally_is_worth_more_when_the_ally_is_strong() {
    let Some(world) = world() else { return };
    // What helps the whole team at once cares less for how strong one of them is.
    let helps = |on: On| matches!(on, On::Ally | On::OwnerAndAlly);
    let ids: Vec<u32> = finished(world)
        .filter(|item| item.pieces.iter().any(|p| helps(p.on)))
        .map(|item| item.id)
        .collect();
    assert!(!ids.is_empty(), "no item helps allies");
    // Without the ally's part of it: what the owner gets too stays.
    let other = altered(world, |item| {
        item.pieces.retain(|p| p.on != On::Ally);
        let shared = item.pieces.iter_mut().filter(|p| p.on == On::OwnerAndAlly);
        shared.for_each(|p| p.on = On::Owner);
    });
    // The dearest items of attack: whoever holds them is worth keeping alive.
    let mut arms: Vec<&ItemSheet> = finished(world)
        .filter(|item| item.stats.contains_key(&GearStat::CritChance))
        .collect();
    arms.sort_by_key(|item| (std::cmp::Reverse(item.price), item.id));
    let arms: Vec<u32> = arms.iter().take(3).map(|item| item.id).collect();
    let mut draw = Draw::new(41);
    let drawn: Vec<(String, f64, f64)> = (0..DRAWS)
        .map(|_| {
            let me = team(world, &mut draw, |_| true).swap_remove(4);
            let mine = allies(world, &mut draw, &me);
            let enemies = team(world, &mut draw, |_| true);
            let with = |held: &[u32]| {
                let mut mine = mine.clone();
                let bottom = |seat: &&mut Seat| seat.lane == Some(coach::Lane::Bottom);
                mine.iter_mut()
                    .filter(bottom)
                    .for_each(|ally| ally.items = holding(held));
                let known = midgame(me.clone(), mine, enemies.clone());
                // Next to what the rest of the item gives: with a strong ally fights are shorter,
                // and a second of them is harder to win for whatever is bought.
                let rest = mean(&worth(&other, &known, &ids));
                alone(world, &other, &known, &ids) / rest.max(0.1)
            };
            (
                me.champion.clone().unwrap_or_default(),
                with(&arms),
                with(&[]),
            )
        })
        .collect();
    holds("helping an ally", &drawn);
}
