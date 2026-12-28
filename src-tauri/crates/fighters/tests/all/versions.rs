//! Forms taken for good, stronger versions of a key, what is done after dying and ultimates that
//! are not one's own, as the simulator gets them.

use combat::{Aim, BoostStat, ControlKind, DamageType, Stat, Delivery, Effect, Event, Fighter, Heals, PacketEffect, Rule, Shape, Theft};
use super::common::{fighter, person, triggered};

fn made(champion: &str, items: &[&str]) -> Fighter {
    fighter(&person(champion, 16), items)
}

#[test]
fn kayn_takes_the_form_his_build_asks_for() {
    // Rhaast heals by what his abilities deal, and by that alone: omnivamp would pay for attacks too.
    let heals = |made: &Fighter| {
        made.effects.iter().any(|effect| matches!(effect, Effect::Rule(Rule::Heals(Heals::Abilities { .. }))))
    };
    let omnivamp = |made: &Fighter| {
        let packets = triggered(made).flat_map(|(.., does)| &does.packets);
        packets.map(|packet| packet.effect).any(|effect| matches!(effect, PacketEffect::Boost { stat: BoostStat::Omnivamp, .. }))
    };
    let rhaast = made("Kayn", &["Warmog's Armor"]);
    assert!(heals(&rhaast) && !omnivamp(&rhaast));
    let assassin = made("Kayn", &["Youmuu's Ghostblade"]);
    assert!(!heals(&assassin) && !omnivamp(&assassin));
}

#[test]
fn renekton_s_fury_strengthens_part_of_his_uses() {
    let w = &made("Renekton", &[]).abilities[1];
    let stun = w.controls.iter().find(|control| control.kind == ControlKind::Stun).expect("a stun");
    // 0.75 seconds plain and 1.5 with Fury.
    assert!(stun.seconds > 0.75 && stun.seconds < 1.5, "{}", stun.seconds);
    // Fury also destroys the shields: in the same one use in three.
    let fury = PacketEffect::Shatter { share: 1.0 / 3.0 };
    assert!(w.packets.iter().any(|packet| packet.effect == fury), "{:?}", w.packets);
}

/// The keys whose uses set off damage that then waits for its cooldown.
fn sets_off(made: &Fighter) -> Vec<u16> {
    let waiting = made.effects.iter().filter_map(|effect| match effect {
        Effect::OnCooldown { counted, .. } => Some(counted.abilities),
        _ => None,
    });
    waiting.collect()
}

#[test]
fn udyr_awakens_the_key_his_build_grows_with() {
    // The claws of Q for who builds attack damage, the storm of R for who builds ability power. His
    // E does nothing a fight reads, so R is the third key.
    let (claws, storm) = (1, 1 << 2);
    let fighting = sets_off(&made("Udyr", &[]));
    let casting = sets_off(&made("Udyr", &["Rabadon's Deathcap"]));
    assert_eq!((fighting, casting), (vec![claws], vec![storm]));
}

#[test]
fn some_go_on_after_falling() {
    for champion in ["Sion", "Karthus", "KogMaw"] {
        let made = made(champion, &[]);
        assert!(made.effects.iter().any(|effect| matches!(effect, Effect::Rule(Rule::PastDeath { .. }))), "{champion}");
    }
    // The egg of Anivia can still be killed.
    let anivia = made("Anivia", &[]);
    assert!(anivia.effects.iter().any(|effect| matches!(effect, Effect::Rule(Rule::Hatch { .. }))));
}

#[test]
fn karthus_casts_his_global_ultimate_after_death() {
    let karthus = made("Karthus", &[]);
    let goes_on = karthus.effects.iter().any(|effect| {
        matches!(effect, Effect::Rule(Rule::PastDeath { casts: true, .. }))
    });
    assert!(goes_on, "Karthus must keep casting after death");
    assert_eq!(karthus.abilities[3].shape, Shape::Everyone);
}

#[test]
fn kogmaw_and_belveth_bursts_have_one_strike_per_enemy() {
    let kogmaw = made("KogMaw", &[]);
    let passive = kogmaw.effects.iter().find_map(|effect| match effect {
        Effect::Rule(Rule::PastDeath { hits, .. }) => Some(hits),
        _ => None,
    });
    assert_eq!(passive.map(Vec::len), Some(1));

    let belveth = made("Belveth", &[]);
    let coral = triggered(&belveth).find_map(|(on, _, does)| {
        if *on != Event::Takedown {
            return None;
        }
        let damage = does
            .packets
            .iter()
            .filter(|packet| matches!(packet.effect, PacketEffect::Damage(_)))
            .count();
        (damage > 0).then_some(damage)
    });
    assert_eq!(coral, Some(1));
}

#[test]
fn belveth_s_true_form_bursts_as_she_takes_someone_down() {
    let belveth = made("Belveth", &[]);
    let burst = triggered(&belveth).any(|(on, _, does)| *on == Event::Takedown && !does.packets.is_empty());
    assert!(burst);
}

#[test]
fn sivir_s_attacks_bring_her_keys_back_only_while_the_ultimate_is_up() {
    let sivir = made("Sivir", &[]);
    let refund = |effect| matches!(effect, PacketEffect::Refund { .. });
    let casts = sivir.abilities.iter().flat_map(|ability| &ability.packets);
    let mut lasting = casts.filter(|packet| refund(packet.effect));
    assert!(lasting.all(|packet| matches!(packet.delivery, Delivery::OnAttacks { .. })));
    assert!(sivir.abilities.iter().flat_map(|ability| &ability.packets).any(|packet| refund(packet.effect)));
    let for_good = triggered(&sivir).any(|(_, _, does)| does.packets.iter().any(|packet| refund(packet.effect)));
    assert!(!for_good);
}

#[test]
fn sylas_may_take_the_ultimates_that_leave_their_owner_as_he_is() {
    let takes = |made: &Fighter| made.abilities.iter().any(|a| matches!(a.theft, Theft::Hijack { .. }));
    let offers = |made: &Fighter| made.abilities.iter().any(|a| a.theft == Theft::Takeable);
    assert!(takes(&made("Sylas", &[])));
    assert!(offers(&made("Lux", &[])));
    assert!(!offers(&made("Nidalee", &[])));
}

#[test]
fn rengar_s_trophies_grow_with_the_match() {
    let share = |level| {
        let made = fighter(&person("Rengar", level), &[]);
        let packets: Vec<_> = triggered(&made).flat_map(|(.., does)| does.packets.clone()).collect();
        let raised = |effect| matches!(effect, PacketEffect::Boost { stat: BoostStat::AttackDamage, .. });
        let trophy = packets.iter().find(|packet| raised(packet.effect)).expect("trophies");
        trophy.amount.terms[0].coef
    };
    // Never past the 25% of five trophies.
    assert!(share(9) > 0.04 && share(9) < share(16) && share(16) < 0.25, "{} {}", share(9), share(16));
}

#[test]
fn a_change_of_form_never_pays_or_gains_twice() {
    // The first four are the champion's own keys; what items add comes after.
    let costs = |made: &Fighter| made.abilities.iter().take(4).map(|ability| ability.mana_cost).collect::<Vec<_>>();
    // Kayn's two forms are the same four keys at the same price.
    let (rhaast, assassin) = (made("Kayn", &["Warmog's Armor"]), made("Kayn", &["Youmuu's Ghostblade"]));
    assert_eq!(costs(&rhaast), costs(&assassin));
    // Fury and heat are no mana: the stronger use costs nothing more.
    for champion in ["Renekton", "Rumble"] {
        assert_eq!(costs(&made(champion, &[])), vec![0.0; 4], "{champion}");
    }
    // The awakened version of a key is not paid for again.
    assert!(triggered(&made("Udyr", &[])).all(|(.., does)| does.mana_cost == 0.0));
    // The stun and the blow with Fury take the place of the plain ones.
    let w = &made("Renekton", &[]).abilities[1];
    let blows = w.packets.iter().filter(|packet| matches!(packet.effect, PacketEffect::Damage(_)));
    assert_eq!((w.controls.len(), blows.count()), (1, 1));
}

#[test]
fn rell_s_mounting_blow_throws_more_than_one() {
    let mounting = &made("Rell", &[]).abilities[2];
    let knocked = mounting.controls.iter().any(|control| control.kind == ControlKind::Airborne);
    assert!(knocked && matches!(mounting.shape, Shape::Area { .. }), "{:?}", mounting.shape);
}

#[test]
fn jayce_s_hammer_hits_around_and_his_gate_speeds_the_team() {
    let mut jayce = person("Jayce", 16);
    jayce.alone = false;
    let made = fighter(&jayce, &[]);
    let around = |packet: &combat::Packet| matches!(packet.aim, Aim::Splash { .. });
    assert!(made.abilities[0].packets.iter().any(around), "{:?}", made.abilities[0].packets);
    let sped = |packet: &combat::Packet| {
        matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::MoveSpeed, .. })
            && matches!(packet.aim, Aim::Ally(_))
    };
    assert!(made.abilities.iter().flat_map(|ability| &ability.packets).any(sped));
}

#[test]
fn udyr_s_awakened_claw_adds_only_what_is_past_the_plain_one() {
    let made = made("Udyr", &[]);
    // Share of the target's health of the two attacks, plain on the key and added when awakened.
    let share = |damage: &combat::Formula| {
        let of_target = damage.terms.iter().filter(|term| term.target && term.stat == Stat::Health);
        of_target.map(|term| term.coef).sum::<f64>()
    };
    let plain: f64 = made.abilities[0].packets.iter().map(|packet| share(&packet.amount)).sum::<f64>() * 2.0;
    let awake = made.effects.iter().filter_map(|effect| match effect {
        Effect::OnCooldown { hits, .. } => Some(hits),
        _ => None,
    });
    let claws = awake.flatten().filter(|strike| strike.kind == DamageType::Physical);
    let added: f64 = claws.map(|strike| share(&strike.damage)).sum();
    assert!(added > 0.0 && added < plain, "{added} added to {plain}");
}

