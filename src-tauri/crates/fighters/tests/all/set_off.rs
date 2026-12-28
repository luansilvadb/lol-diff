//! What an attack, a hit or a cast sets off comes from that and from nothing else: each rule on the
//! champions that showed it, by hand from the words of the game.

use combat::{simulate, Ability, BoostStat, Effect, Event, Fighter, PacketEffect, Scene, Shape, Stats};
use super::common::{at_11, cast, close, fighter, given_back, on, raised, struck, triggered};

const Q: usize = 0;
const W: usize = 1;
const R: usize = 3;
const ATTACKS: Event = Event::Counted(combat::Counted::ATTACKS);

#[test]
fn an_ability_that_hits_gives_karma_four_seconds_of_her_ultimate_back() {
    let made = fighter(&at_11("Karma"), &[]);
    let hits = |on: &Event| matches!(on, Event::Counted(counted) if !counted.attacks);
    assert_eq!(given_back(&made, hits), [(1 << R, false, 4.0)]);
}

#[test]
fn only_the_two_attacks_a_cast_empowers_give_taric_time_back() {
    let made = fighter(&at_11("Taric"), &[]);
    // 2 seconds less what haste leaves of one: a second for each of the two attacks, with no haste.
    let found = given_back(&made, |on| matches!(on, Event::Cast(_)));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, 0b0111);
    close(found[0].2, 2.0);
    assert!(given_back(&made, |on| *on == ATTACKS).is_empty());
}

#[test]
fn the_speed_of_an_empowered_attack_ends_with_it() {
    // Twice Taric's own speed for two attacks, and Sylas's for the one each cast arms: not for the
    // four or five seconds they have to make them.
    for (name, attacks, bonus) in [("Taric", 2.0, 1.0), ("Sylas", 1.0, 1.25), ("Udyr", 2.0, 0.3)] {
        let made = fighter(&at_11(name), &[]);
        let (_, amount, seconds) = raised(&made, BoostStat::AttackSpeed).expect("it comes with a cast");
        close(amount, bonus);
        close(seconds, attacks / (made.stats.attack_speed + made.stats.attack_speed_ratio * bonus));
    }
}

#[test]
fn a_bonus_for_coming_out_of_hiding_is_not_there_after_each_cast() {
    let made = fighter(&at_11("Teemo"), &[]);
    let (event, amount, seconds) = raised(&made, BoostStat::AttackSpeed).expect("he hides before some fights");
    assert_eq!(event, Event::Start);
    close(seconds, 5.0);
    // 60% at level 11, in one fight of every two.
    assert!((0.2..=0.4).contains(&amount), "{amount}");
}

/// The seconds a passive with a cooldown of its own takes to come back.
fn waits(made: &Fighter) -> f64 {
    let found = made.effects.iter().find_map(|effect| match effect {
        Effect::OnCooldown { cooldown, .. } => Some(*cooldown),
        _ => None,
    });
    found.expect("it waits")
}

#[test]
fn a_keg_that_goes_off_brings_the_burning_attack_back() {
    let wait = waits(&fighter(&at_11("Gangplank"), &[]));
    assert!((8.0..14.0).contains(&wait), "{wait} of the 15 seconds");
}

#[test]
fn each_hit_of_a_key_that_ramps_up_brings_the_next_sooner_and_stronger() {
    let made = fighter(&at_11("Hecarim"), &[]);
    let rampage = &made.abilities[Q];
    // 4 seconds, less 0.75 for each of up to three stacks: 4, 3.25, 2.5 and then 1.75.
    assert!((1.75..3.4).contains(&rampage.cooldown), "{}", rampage.cooldown);
    let sheet = super::common::key("Hecarim", gamedata::kit::Slot::Q);
    assert_eq!(sheet.cooldown, [4.0]);
    // Rank 5 with no items: 3% more for each stack, three at most.
    let plain = cast(&made, rampage)[0];
    let alone = 180.0 + 0.9 * made.stats.bonus_attack_damage;
    assert!(plain > alone * 1.02 && plain < alone * 1.12, "{plain} for {alone}");
}

#[test]
fn an_axe_caught_brings_blood_rush_back() {
    let made = fighter(&at_11("Draven"), &[]);
    let found = given_back(&made, |on| *on == ATTACKS);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].0, found[0].1), (1 << W, true));
    assert!((0.5..1.0).contains(&found[0].2), "he drops some");
    assert!(given_back(&made, |on| matches!(on, Event::Counted(c) if !c.attacks)).is_empty(), "not by throwing them");
}

#[test]
fn empowered_attacks_fill_the_charges_of_starlights_touch() {
    // One every 15 seconds by itself: 75 for the five of rank 5.
    let made = fighter(&at_11("Taric"), &[]);
    assert!((10.0..45.0).contains(&made.abilities[Q].cooldown), "{}", made.abilities[Q].cooldown);
}

#[test]
fn spending_the_fury_heals_reksai() {
    let made = fighter(&at_11("RekSai"), &[]);
    let heals = |does: &Ability| {
        does.packets.iter().filter(|p| p.effect == PacketEffect::Heal).map(|p| on(&made, &p.amount)).sum::<f64>()
    };
    let healed: f64 =
        triggered(&made).filter(|(on, ..)| matches!(on, Event::Cast(_))).map(|(_, _, does)| heals(does)).sum();
    // 9% to 21% of her health with the bar full.
    let share = healed / made.stats.health;
    assert!((0.05..=0.16).contains(&share), "{share}");
}

#[test]
fn the_pillar_of_brand_hurts_who_is_ablaze_a_quarter_more() {
    let made = fighter(&at_11("Brand"), &[]);
    let pillar = combat::Counted { attacks: false, abilities: 1 << W };
    let more = made.effects.iter().find_map(|effect| match effect {
        Effect::Mark { spent, hits, .. } if *spent == pillar => Some(struck(&made, hits)[1]),
        _ => None,
    });
    close(more.expect("what the pillar adds on the ablaze"), 0.25 * cast(&made, &made.abilities[W])[1]);
}

#[test]
fn the_e_of_vex_gives_a_quarter_of_the_wait_of_her_fear_back() {
    let made = fighter(&at_11("Vex"), &[]);
    let wait = triggered(&made).find_map(|(on, _, does)| match on {
        Event::Counted(counted) if !counted.attacks => Some(does.cooldown),
        _ => None,
    });
    // 19 seconds at this level, and every E that lands takes a quarter of them off.
    let wait = wait.expect("the fear");
    assert!(wait > 14.0 && wait < 18.0, "{wait}");
}

/// What `darius` is healed by against four who only stand there.
fn healed(darius: &Fighter) -> f64 {
    let stats = Stats { health: 1.0e6, attack_range: 5000.0, move_speed: 340.0, ..Stats::default() };
    let standing = Fighter { stats, level: 1, ..Fighter::default() };
    let fought = simulate(Scene::TeamFight, std::slice::from_ref(darius), &vec![standing; 4]);
    fought.expect("the fight").mine[0].damage_prevented
}

#[test]
fn the_blade_of_darius_heals_once_for_each_enemy_it_cuts() {
    // 17% of the health he is missing, off each: with nobody hurting him, all the health his
    // fight gives back comes from that.
    let mut darius = fighter(&at_11("Darius"), &[]);
    darius.current_health = Some(0.2 * darius.stats.health);
    // The same fight and the same casts, with a blade that only ever cuts one.
    let mut narrow = darius.clone();
    narrow.abilities[Q].shape = Shape::Single;
    let (one, more) = (healed(&narrow), healed(&darius));
    assert!(one > 100.0, "{one:.0} healed off one");
    assert!(more > 1.2 * one, "{more:.0} off several is not once for each, {one:.0} off one");
}
