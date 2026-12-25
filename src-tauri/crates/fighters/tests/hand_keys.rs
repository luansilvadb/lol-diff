//! How often a key comes back, whose rank it goes by and what lasts for good, worked out by hand.

mod common;

use combat::{Ability, Aim, BoostStat, Counted, Effect, Fighter, PacketEffect};
use common::{at_11, close, fighter, on, on_hits, person, struck, TEN_LEVELS};
use fighters::Person;

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

/// How large a bonus the key gives the champion itself, and for how long.
fn raised(made: &Fighter, key: &Ability, wanted: BoostStat) -> Option<(f64, f64)> {
    key.packets.iter().filter(|packet| packet.aim == Aim::Caster).find_map(|packet| match packet.effect {
        PacketEffect::Boost { stat, seconds } if stat == wanted => Some((on(made, &packet.amount), seconds)),
        _ => None,
    })
}

/// What has to happen before the key opens, and how many times.
fn opened_by(made: &Fighter, key: usize) -> Vec<(Counted, u16)> {
    let gate = |effect: &Effect| match effect {
        Effect::Stored { counted, max, release: Some(opens), .. } if usize::from(*opens) == key => {
            Some((*counted, *max))
        }
        _ => None,
    };
    made.effects.iter().filter_map(gate).collect()
}

#[test]
fn a_key_that_has_to_be_earned_is_not_there_as_the_fight_starts() {
    // Six grades of style, from anything but the ultimate itself.
    let samira = fighter(&at_11("Samira"), &[]);
    let gates = opened_by(&samira, R);
    assert!(!gates.is_empty());
    assert!(gates.iter().all(|(counted, times)| counted.attacks && counted.abilities == 0b0111 && *times == 6));
    // Four attacks, and then again only once the six seconds it lasts are over.
    let ashe = fighter(&at_11("Ashe"), &[]);
    assert!(opened_by(&ashe, Q).iter().all(|(counted, times)| *counted == Counted::ATTACKS && *times == 4));
    assert!(!opened_by(&ashe, Q).is_empty());
    close(ashe.abilities[Q].cooldown, 6.0 + 4.0 / ashe.stats.attack_speed);
    // One with nothing but a cooldown is there at once.
    assert!(opened_by(&ashe, W).is_empty());
}

#[test]
fn a_cooldown_cut_by_another_key_goes_by_its_own_rank() {
    // In the wolf's ground the arrows take 2 s at rank 5, whatever rank the wolf has.
    close(fighter(&at_11("Kindred"), &[]).abilities[Q].cooldown, 2.0);
}

#[test]
fn a_cut_there_for_part_of_the_fights_adds_uses_and_not_seconds() {
    // Final Hour at rank 2 takes 40% off Tumble's 2 s, in 60 of every 85 seconds.
    let often = 60.0 / 85.0;
    let uses = (1.0 - often) / 2.0 + often / (2.0 * 0.6);
    close(fighter(&at_11("Vayne"), &[]).abilities[Q].cooldown, 1.0 / uses);
}

#[test]
fn a_copy_hits_with_the_rank_of_what_it_copies() {
    // The shadow is of rank 1 and throws the shuriken of rank 5: 240 + 100% bonus attack damage.
    let zed = fighter(&at_11("Zed"), &["Long Sword"]);
    let copies: Vec<f64> = zed
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Echo { copied: 1, hits, .. } => Some(struck(&zed, hits)[0]),
            _ => None,
        })
        .collect();
    assert_eq!(copies.len(), 2, "the shadow of W and the one of R");
    copies.iter().for_each(|dealt| close(*dealt, 240.0 + 10.0));
    // The spear that comes down with the ultimate is the one of Q.
    let pantheon = fighter(&at_11("Pantheon"), &[]);
    let spear = |key: usize| on(&pantheon, &pantheon.abilities[key].packets[0].amount);
    close(spear(R), spear(Q));
}

#[test]
fn an_attack_speed_no_item_raises_still_grows() {
    // Jhin: 0.625 and 3% a level.
    close(fighter(&person("Jhin", 11), &[]).stats.attack_speed, 0.625 * (1.0 + 0.03 * TEN_LEVELS));
}

#[test]
fn an_effect_of_every_attack_is_not_only_of_the_empowered_ones() {
    // 1% of the 3000 health of the target, with no bonus attack damage.
    close(on_hits(&fighter(&at_11("Shyvana"), &[]))[1], 30.0);
}

#[test]
fn what_never_ends_is_there_without_the_key() {
    // Caustic Spittle gives 25% at rank 5 for as long as it is learned; the rest comes with levels.
    let kogmaw = fighter(&at_11("KogMaw"), &[]);
    close(kogmaw.stats.attack_speed, 0.665 * (1.0 + 0.0265 * TEN_LEVELS + 0.25));
    assert_eq!(raised(&kogmaw, &kogmaw.abilities[Q], BoostStat::AttackSpeed), None);
    // Tryndamere's fury at his wounds needs no Bloodlust either.
    let tryndamere = fighter(&at_11("Tryndamere"), &[]);
    let by_itself = tryndamere.effects.iter().any(|effect| {
        matches!(effect, Effect::Triggered { on: combat::Event::Every, does, .. }
            if raised(&tryndamere, does, BoostStat::AttackDamage).is_some())
    });
    assert!(by_itself);
    assert_eq!(raised(&tryndamere, &tryndamere.abilities[Q], BoostStat::AttackDamage), None);
}

#[test]
fn a_charge_gets_shorter_with_attack_speed_down_to_its_floor() {
    // 1.2 s less 0.4 s for each 100%, never under 0.6 s; she runs for that long.
    let charge = |items: &[&str]| {
        let kaisa = fighter(&at_11("Kaisa"), items);
        let key = &kaisa.abilities[E];
        let running = raised(&kaisa, key, BoostStat::MoveSpeed).expect("she runs while charging");
        close(running.1, key.cast_time);
        key.cast_time
    };
    close(charge(&[]), 1.2 - 0.4 * 0.018 * TEN_LEVELS);
    close(charge(&["Berserker's Greaves"]), 1.2 - 0.4 * (0.018 * TEN_LEVELS + 0.30));
    let most = ["Berserker's Greaves", "Phantom Dancer", "Nashor's Tooth", "Guinsoo's Rageblade", "Runaan's Hurricane"];
    close(charge(&most), 0.6);
}

#[test]
fn damage_dealt_again_is_a_share_of_what_was_dealt() {
    // Death Mark at rank 2, for the 3 s it lasts; Yone's soul at rank 3, for 5 s.
    let zed = fighter(&at_11("Zed"), &[]);
    assert_eq!(raised(&zed, &zed.abilities[R], BoostStat::Damage), Some((0.4, 3.0)));
    let yone = fighter(&at_11("Yone"), &[]);
    let (share, seconds) = raised(&yone, &yone.abilities[E], BoostStat::Damage).expect("the soul comes back");
    assert!((0.25..=0.35).contains(&share) && seconds == 5.0, "{share} for {seconds}");
}

#[test]
fn a_key_with_no_cooldown_left_goes_on_without_a_pause() {
    // Purge at rank 5 stays on: haste has nothing to shorten.
    let urgot = Person { ranks: Some([3, 5, 1, 2]), ..person("Urgot", 11) };
    for items in [&[][..], &["Black Cleaver"]] {
        let made = fighter(&urgot, items);
        let purge = &made.abilities[W];
        let lasts = purge.channel.as_ref().expect("he fires on").seconds;
        close(purge.cooldown / (1.0 + made.stats.ability_haste / 100.0), lasts);
    }
}

#[test]
fn six_legs_cool_down_side_by_side() {
    // Each of Urgot's is back 5 s after it fired at level 11: six in 5 s, and not one in 5 s.
    let urgot = fighter(&at_11("Urgot"), &[]);
    let legs = urgot.effects.iter().find_map(|effect| match effect {
        Effect::OnCooldown { cooldown, hits, .. } => Some((*cooldown, struck(&urgot, hits)[0])),
        _ => None,
    });
    let (cooldown, dealt) = legs.expect("the legs fire");
    close(cooldown, 5.0 / 6.0);
    close(dealt, 0.76 * urgot.stats.base_attack_damage + 0.05 * 3000.0);
}
