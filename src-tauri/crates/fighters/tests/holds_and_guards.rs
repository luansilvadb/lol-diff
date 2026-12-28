//! What stops an enemy and what keeps one off, against what the texts and the records of the game say.

mod common;

use combat::{Ability, Aim, ControlKind, Fighter, Packet, PacketEffect, StateKind};
use common::{at_11, fighter, read_kits, target, triggered};
use fighters::Person;
use gamedata::kit::{BoostStat, Mechanic};

const Q: usize = 0;
const W: usize = 1;
const E: usize = 2;
const R: usize = 3;

fn made(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

fn with_friends(champion: &str) -> Fighter {
    fighter(&Person { alone: false, ..at_11(champion) }, &[])
}

/// The states an ability gives: which, for how long, how near and to whom.
fn states(ability: &Ability) -> Vec<(StateKind, f64, f64, Aim)> {
    let state = |packet: &Packet| match packet.effect {
        PacketEffect::State { kind, seconds } => Some((kind, seconds, packet.amount.flat, packet.aim)),
        _ => None,
    };
    ability.packets.iter().filter_map(state).collect()
}

fn does(ability: &Ability, wanted: PacketEffect) -> Option<f64> {
    let found = ability.packets.iter().find(|packet| packet.effect == wanted && packet.aim == Aim::Enemy);
    found.map(|packet| packet.amount.flat)
}

#[test]
fn what_weakens_never_gives() {
    let (_, kits) = read_kits();
    let mut weakened = 0;
    for (champion, kit) in &kits {
        for mechanic in &kit.mechanics {
            let Mechanic::Weaken { boosts, .. } = mechanic else { continue };
            weakened += 1;
            for boost in boosts {
                // Of the simulator's boosts, those aimed at an enemy only ever take away.
                let all = boost.amount.terms.iter().flat_map(|term| &term.coef);
                assert!(all.clone().count() > 0 && all.clone().all(|share| *share < 0.0), "{champion}: {boost:?}");
            }
        }
    }
    assert!(weakened >= 7, "{weakened}");
}

#[test]
fn sleep_comes_after_the_drowsiness_and_is_not_a_stun() {
    // Lillia: 1.5 s drowsy, then asleep for 2.5 at the second rank. Zoe: 1.4 s, then 2.25.
    for (champion, key, wait) in [("Lillia", R, 1.5), ("Zoe", E, 1.4)] {
        let made = made(champion);
        let nap = triggered(&made).find_map(|(_, _, does)| {
            let asleep = does.controls.iter().find(|control| control.kind == ControlKind::Sleep)?;
            Some((does.lands_after, asleep.seconds))
        });
        let (after, seconds) = nap.unwrap_or_else(|| panic!("{champion} puts nobody to sleep"));
        assert!((after - wait).abs() < 1e-6 && (2.0..3.1).contains(&seconds), "{champion}: {after} {seconds}");
        assert!(made.abilities[key].controls.is_empty(), "{champion} holds nobody at once");
    }
}

#[test]
fn whom_bard_puts_in_stasis_cannot_be_hurt_either() {
    let bard = made("Bard");
    // His portal is no key of a fight, so his third one there is the ultimate.
    let ultimate = bard.abilities.get(E).expect("nothing but a stasis is something");
    assert_eq!(states(ultimate), [(StateKind::Stasis, 2.5, 0.0, Aim::Enemy)]);
    assert!(ultimate.controls.is_empty());
}

#[test]
fn a_guard_against_those_far_away_says_how_far() {
    // 450 units and four seconds for the one, the 370 of the mist for the other.
    for (champion, key, within) in [("XinZhao", R, 450.0), ("Gwen", W, 370.0)] {
        let made = made(champion);
        assert_eq!(states(&made.abilities[key]), [(StateKind::Shrouded, 4.0, within, Aim::Caster)], "{champion}");
    }
    let xin = made("XinZhao");
    let less =
        |packet: &Packet| matches!(packet.effect, PacketEffect::Boost { stat: combat::BoostStat::DamageReduction, .. });
    assert!(!xin.abilities[R].packets.iter().any(less), "nothing of a duel");
}

#[test]
fn a_wall_stops_projectiles_and_not_blows() {
    // Yasuo's stays where it was put for 4 s; Mel's goes with her for three quarters of one.
    for (champion, seconds) in [("Yasuo", 2.5), ("Mel", 0.75)] {
        let all = states(&made(champion).abilities[W]);
        let wall = all.iter().find(|(kind, ..)| *kind == StateKind::Walled).map(|state| state.1);
        assert_eq!(wall, Some(seconds), "{champion}");
        assert!(all.iter().all(|(kind, ..)| *kind != StateKind::Evasive), "{champion}");
    }
    // Jax dodges the attacks of everyone.
    assert!(states(&made("Jax").abilities[E]).iter().any(|(kind, ..)| *kind == StateKind::Evasive));
}

#[test]
fn two_go_where_nobody_else_gets_to() {
    let alone = PacketEffect::Isolate { seconds: 7.0 };
    assert!(does(&made("Mordekaiser").abilities[R], alone).is_some());
}

#[test]
fn some_break_shields() {
    for (champion, key) in [("Blitzcrank", R), ("Rell", Q)] {
        assert!(does(&made(champion).abilities[key], PacketEffect::Shatter { share: 1.0 }).is_some(), "{champion}");
    }
}

#[test]
fn a_channel_holds_its_caster_and_a_stun_ends_it() {
    let held = |champion: &str, key: usize| made(champion).abilities[key].channeled;
    let rows = [
        ("Katarina", R),
        ("MissFortune", R),
        ("Malzahar", R),
        ("Jhin", R),
        ("Warwick", R),
        ("Xerath", R),
        ("Velkoz", R),
        ("Fiddlesticks", W),
        ("Janna", R),
        ("Nunu", R),
    ];
    for (champion, key) in rows {
        let how = held(champion, key);
        assert!(how.stands && how.breaks, "{champion}: {how:?}");
    }
    // Akshan aims his shots walking, and nothing stops him.
    for (champion, key) in [("Akshan", R), ("Pantheon", E), ("Garen", E)] {
        assert_eq!(held(champion, key), Default::default(), "{champion}");
    }
    // Janna heals for three seconds, all of them standing there; Nunu is as long at it, with the snow
    // and the shield there from the start.
    assert_eq!(made("Janna").abilities[R].cast_time, 3.0);
    let nunu = made("Nunu");
    assert!(nunu.abilities[R].cast_time < 0.1 && nunu.abilities[R].channeled.after == 3.0);
}

#[test]
fn what_throws_an_enemy_moves_it() {
    // A hook brings whoever it catches all the way.
    for (champion, key) in [("Blitzcrank", Q), ("Pyke", Q), ("Darius", E), ("Thresh", E)] {
        let ability = &made(champion).abilities[key];
        assert_eq!(does(ability, PacketEffect::Pull), Some(ability.range), "{champion}");
        assert_eq!(does(ability, PacketEffect::Push), None, "{champion}");
    }
    for champion in ["Gragas", "Janna", "LeeSin", "Vayne", "Tristana"] {
        let pushed = made(champion).abilities.iter().find_map(|key| does(key, PacketEffect::Push));
        assert!(pushed.is_some_and(|units| (300.0..=600.0).contains(&units)), "{champion}: {pushed:?}");
    }
    // Being lifted where one stands moves nobody.
    let lifted = &made("Chogath").abilities[Q];
    assert!(does(lifted, PacketEffect::Push).is_none() && does(lifted, PacketEffect::Pull).is_none());
}

#[test]
fn the_berserk_only_leave_a_team_alone() {
    let holds =
        |made: Fighter| -> Vec<ControlKind> { made.abilities[R].controls.iter().map(|control| control.kind).collect() };
    // Alone with her, Renata is whom they hit.
    assert_eq!(holds(made("Renata")), [ControlKind::Silence]);
    assert_eq!(holds(with_friends("Renata")), [ControlKind::Silence, ControlKind::Disarm]);
    // And whoever stands beside them takes their attacks: 100 a blow, one a second, for 1.75 s.
    let ordinary = combat::Stats { base_attack_damage: 100.0, attack_speed: 1.0, ..target() };
    let hurt = |made: &Fighter| -> f64 {
        let beside = made.abilities[R].packets.iter().filter(|packet| matches!(packet.aim, Aim::Splash { .. }));
        beside.map(|packet| fighters::worth(&packet.amount, &made.stats, &ordinary)).sum()
    };
    assert_eq!(hurt(&made("Renata")), 0.0);
    assert!((hurt(&with_friends("Renata")) - 175.0).abs() < 1.0);
}

#[test]
fn what_the_cursed_take_more_of_is_in_the_sheet_as_what_they_lose() {
    // Hemoplague: 10% more damage from everybody.
    let (_, kits) = read_kits();
    let sheet = &kits["vladimir"];
    let curse = sheet.mechanics.iter().find_map(|mechanic| match mechanic {
        Mechanic::Weaken { boosts, .. } => boosts.iter().find(|boost| boost.stat == BoostStat::DamageReduction),
        _ => None,
    });
    let amount = &curse.expect("a curse").amount;
    assert_eq!(amount.value(1, 11, &|_| 0.0), -0.1);
}
