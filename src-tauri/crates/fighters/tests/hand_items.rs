//! What items add to a fight, worked out by hand from the wiki's figures (patch 16.24).

mod common;

use combat::{Condition, Effect, Event};
use common::{after, attacking, cast, close, fighter, on, on_hits, person, struck, target};

/// The ability inside the one triggered effect that answers `on`.
fn triggered(fighter: &combat::Fighter, wanted: impl Fn(&Event) -> bool) -> &combat::Ability {
    let find = |effect: &'_ _| match effect {
        Effect::Triggered { on, does, .. } if wanted(on) => Some(&**does as *const combat::Ability),
        _ => None,
    };
    let at = fighter.effects.iter().position(|effect| find(effect).is_some()).expect("the item sets something off");
    match &fighter.effects[at] {
        Effect::Triggered { does, .. } => does,
        _ => unreachable!("just found there"),
    }
}

#[test]
fn blade_of_the_ruined_king() {
    // 6% of what is left for a ranged champion, 9% for a melee one; the middle of a fight is
    // taken as 60% of 3000.
    let left = 3000.0 * 0.6;
    let vayne = fighter(&person("Vayne", 11), &["Blade of The Ruined King"]);
    close(on_hits(&vayne)[0], 0.06 * left);
    let garen = fighter(&person("Garen", 11), &["Blade of The Ruined King"]);
    close(on_hits(&garen)[0], 0.09 * left);
}

#[test]
fn trinity_force_after_an_ability() {
    // Twice the base attack damage, every 1.5 s at most.
    let garen = fighter(&person("Garen", 11), &["Trinity Force"]);
    let spellblade = garen.effects.iter().find_map(|effect| match effect {
        Effect::AfterCast { hits, cooldown, .. } => Some((hits, *cooldown)),
        _ => None,
    });
    let (hits, cooldown) = spellblade.expect("it empowers the attack after a cast");
    close(after(struck(&garen, hits)), 2.0 * (69.0 + 4.5 * 8.775) * 0.5);
    close(cooldown, 1.5);
}

#[test]
fn lich_bane_after_an_ability() {
    // 75% of the base attack damage and 45% of the 100 ability power, as magic.
    let lux = fighter(&person("Lux", 11), &["Lich Bane"]);
    let hits = lux.effects.iter().find_map(|effect| match effect {
        Effect::AfterCast { hits, .. } => Some(hits),
        _ => None,
    });
    let by_hand = 0.75 * (54.0 + 3.3 * 8.775) + 0.45 * 100.0;
    close(after(struck(&lux, hits.expect("it empowers an attack"))), by_hand / 1.5);
}

#[test]
fn eclipse_every_second_hit() {
    // 8% of 3000 to the target and a shield of 150 + 40% of the 60 it gives, every 6 s.
    let garen = fighter(&person("Garen", 11), &["Eclipse"]);
    // Two hits on the same champion within 2 s.
    let moon = triggered(&garen, |on| matches!(on, Event::Nth { every: 2, within: 2.0, .. }));
    close(cast(&garen, moon)[0], 0.08 * 3000.0);
    let shield = moon.packets.iter().find(|p| matches!(p.effect, combat::PacketEffect::Shield { .. }));
    close(on(&garen, &shield.expect("it shields").amount), 150.0 + 0.40 * 60.0);
    close(moon.cooldown, 6.0);
}

#[test]
fn liandry_burns_six_percent_and_raises_six_more() {
    let lux = fighter(&person("Lux", 11), &["Liandry's Torment"]);
    let burn = lux.effects.iter().find_map(|effect| match effect {
        Effect::Burn { seconds, hits, .. } => Some(seconds * struck(&lux, hits)[1]),
        _ => None,
    });
    // 1% every half second for 3 s.
    close(burn.expect("it burns"), 0.06 * 3000.0);
    let most = lux.effects.iter().find_map(|effect| match effect {
        Effect::Amplify { share, when: Condition::Ramp { to, .. } } => Some((*share, *to)),
        _ => None,
    });
    let (share, seconds) = most.expect("it raises the damage");
    close(share, 0.06);
    close(seconds, 3.0);
}

#[test]
fn guinsoo_on_hit_and_at_four_stacks() {
    let jinx = fighter(&person("Jinx", 11), &["Guinsoo's Rageblade"]);
    close(on_hits(&jinx)[1], 30.0);
    let stacks = jinx.effects.iter().any(|effect| {
        let Effect::Stacks(stacks) = effect else { return false };
        (stacks.per_attack, stacks.max, stacks.seconds) == (1.0, 4.0, 4.0)
            && (stacks.each.attack_speed - 0.08).abs() < 1e-9
    });
    assert!(stacks, "8% attack speed for each of 4 attacks, for 4 s after the last");
}

#[test]
fn black_cleaver_takes_thirty_percent_of_the_armor() {
    let garen = fighter(&person("Garen", 11), &["Black Cleaver"]);
    let carve = garen.effects.iter().find_map(|effect| match effect {
        Effect::Shred { armor, max_stacks, .. } => Some(armor * max_stacks),
        _ => None,
    });
    close(carve.expect("it cuts armor"), 0.30);
    // 100 armor becomes 70: an attack goes from 50% to 100 / 170 of itself.
    let without = fighter(&person("Garen", 11), &[]);
    let quiet = |mut one: combat::Fighter| {
        one.effects.retain(|effect| matches!(effect, Effect::Shred { .. }));
        one.stats.bonus_attack_damage = 0.0;
        one
    };
    let gain = attacking(&quiet(garen), 100.0) / attacking(&quiet(without), 100.0);
    assert!((gain - 200.0 / 170.0).abs() < 0.02, "gain {gain:.3}, by hand {:.3}", 200.0 / 170.0);
}

#[test]
fn muramana_on_attacks_and_on_abilities() {
    // 1.2% of the mana on attacks, 3% on the abilities of a ranged champion.
    let ezreal = fighter(&person("Ezreal", 11), &["Muramana"]);
    let mana = 375.0 + 70.0 * 8.775 + 1000.0;
    close(on_hits(&ezreal)[0], 0.012 * mana);
    // His own mark gives mana back on the same kind of event, and deals nothing.
    let shock = triggered(
        &ezreal,
        |on| matches!(on, Event::Counted(counted) if !counted.attacks && counted.abilities.count_ones() > 1),
    );
    close(cast(&ezreal, shock)[0], 0.03 * mana);
}

#[test]
fn heartsteel_every_thirty_seconds() {
    // 70 + 6% of all the health, 900 of which it brings.
    let garen = fighter(&person("Garen", 11), &["Heartsteel"]);
    let blow = triggered(&garen, |on| matches!(on, Event::Counted(_)));
    close(cast(&garen, blow)[0], 70.0 + 0.06 * (690.0 + 98.0 * 8.775 + 900.0));
    close(blow.cooldown, 30.0);
}

#[test]
fn heartsteel_grows_by_the_blows_it_has_landed() {
    // Each one leaves a tenth of itself: 7 + 0.6% of the health.
    let (id, _) = common::item("Heartsteel");
    let prepared = fighters::prepare(common::sheets(), &person("Garen", 11)).expect("Garen has a sheet");
    let bare = prepared.with(&[(id, 0.0)]).stats.health;
    let gained = prepared.with(&[(id, 10.0)]).stats.health - bare;
    close(gained, 10.0 * (7.0 + 0.006 * bare));
}

#[test]
fn kraken_slayer_every_third_attack() {
    // 150 + 5 a level from 9 on is 165 at 11; up to 75% more by missing health, here 40% of it.
    let garen = fighter(&person("Garen", 11), &["Kraken Slayer"]);
    let third = garen.effects.iter().find_map(|effect| match effect {
        Effect::EveryNth { every: 3, hits, .. } => Some(struck(&garen, hits)[0]),
        _ => None,
    });
    close(third.expect("every third attack"), 165.0 * (1.0 + 0.75 * 0.4));
}

#[test]
fn nashors_tooth_and_wits_end_on_hit() {
    // 15 + 15% of 80, and 45: all of it magic.
    let lux = fighter(&person("Lux", 11), &["Nashor's Tooth", "Wit's End"]);
    close(after(on_hits(&lux)), (15.0 + 0.15 * 80.0 + 45.0) / 1.5);
}

#[test]
fn ludens_echo_puts_every_charge_on_a_lone_target() {
    // 75 + 5% of 100, and the five charges left deal a fifth of that each.
    let lux = fighter(&person("Lux", 11), &["Luden's Echo"]);
    let echo = triggered(&lux, |on| matches!(on, Event::Counted(_)));
    close(cast(&lux, echo)[1], (75.0 + 5.0) * 2.0);
}

#[test]
fn sunfire_burns_once_and_not_three_times_over() {
    // 20 + 1.5% of the 350 health it brings, each second.
    let garen = fighter(&person("Garen", 11), &["Sunfire Aegis"]);
    let burn = triggered(&garen, |on| matches!(on, Event::Every));
    let dealt: f64 = burn.packets.iter().map(|packet| on(&garen, &packet.amount)).sum();
    close(dealt / burn.cooldown, 20.0 + 0.015 * 350.0);
}

#[test]
fn giant_slayer_is_fifteen_percent_at_1500_bonus_health() {
    let jinx = fighter(&person("Jinx", 11), &["Lord Dominik's Regards"]);
    let share = jinx.effects.iter().find_map(|effect| match effect {
        Effect::Amplify { share, when: Condition::Ramp { from, to, .. } } => Some(share / (to - from)),
        _ => None,
    });
    let target = target();
    close(share.expect("it reads health") * (target.health - target.base_health), 0.01 * 12.0);
}
