//! Speeds, ranges and ranks the sheets take from the game's files, and what the fighter does with them.

use super::common::{at_11, close, fighter, key, on, person, read_gear, read_kits};
use combat::{BoostStat, Delivery, Effect, Fighter, PacketEffect, Rule, Shape};
use fighters::{prepare, Person, Sheets};
use gamedata::kit::{BoostStat as Raised, Mechanic, Slot};

const Q: usize = 0;
const R: usize = 3;

#[test]
fn what_flies_has_the_speed_of_what_is_thrown() {
    assert_eq!(key("Syndra", Slot::W).missile_speed, Some(1450.0));
    assert_eq!(key("Nunu", Slot::W).missile_speed, Some(510.0));
    assert_eq!(key("Malphite", Slot::R).missile_speed, Some(1835.0));
    assert!(key("Maokai", Slot::R).missile_speed.is_some_and(|speed| speed > 350.0));
    assert_eq!(key("Yuumi", Slot::Q).missile_speed, Some(950.0));
}

#[test]
fn a_bonus_doubled_while_low_is_there_plain_or_doubled_by_how_often_one_is_low() {
    let armor = |w| fighter(&Person { ranks: Some([5, w, 3, 2]), ..at_11("Poppy") }, &[]).stats.armor;
    // 16% of her armor, 32% below 40% health, which half of the fights see.
    close(armor(1) / armor(0), 1.0 + 0.5 * 0.16 + 0.5 * 0.32);
}

/// Poppy's W with a second raise like its passive one, written as the reader writes it, and one of
/// the same stat for some seconds.
#[test]
fn only_what_is_doubled_is_weighed_by_how_often_one_is_low() {
    let (champions, mut kits) = read_kits();
    let poppy = kits.get_mut("poppy").expect("a sheet of Poppy");
    let w = poppy.abilities.iter_mut().find(|ability| ability.slot == Slot::W).expect("her W");
    let armor = |boost: &&gamedata::kit::Boost| boost.stat == Raised::Armor;
    let twice: Vec<_> = w.boosts.iter().filter(armor).cloned().collect();
    assert_eq!(twice.len(), 2, "plain and doubled: {twice:?}");
    w.boosts.extend(twice);
    let need = w.depends.iter().find(|need| need.what == "Armor").cloned().expect("what the doubled one needs");
    w.depends.push(need);
    let hurried = w.boosts.iter().find(|boost| boost.stat == Raised::MoveSpeed).cloned().expect("her hurry");
    w.boosts.push(gamedata::kit::Boost { stat: Raised::Armor, ..hurried });

    let sheets = Sheets::new(&champions, kits, read_gear());
    let ranked = |w| {
        let person = Person { ranks: Some([5, w, 3, 2]), ..at_11("Poppy") };
        prepare(&sheets, &person).expect("the champion has a sheet").with(&[])
    };
    let (without, with) = (ranked(0), ranked(1));
    close(with.stats.armor / without.stats.armor, 1.0 + 2.0 * (0.5 * 0.16 + 0.5 * 0.32));
    // Whole: the 0.4 of her hurry, raising armor here.
    let packets = with.abilities.iter().flat_map(|ability| &ability.packets);
    let for_a_while = packets.filter_map(|packet| match packet.effect {
        PacketEffect::Boost { stat: BoostStat::Armor, .. } => Some(on(&with, &packet.amount)),
        _ => None,
    });
    close(for_a_while.sum(), 0.4);
}

#[test]
fn a_key_reaches_as_far_as_what_it_throws() {
    assert_eq!(key("Xayah", Slot::Q).range, Some(1100.0));
    assert_eq!(key("Chogath", Slot::W).range, Some(585.0));
    assert_eq!(key("Evelynn", Slot::R).range, Some(500.0));
    assert_eq!(key("Yuumi", Slot::Q).range, Some(1250.0));
}

#[test]
fn an_attack_turned_into_a_key_reaches_as_far_as_it() {
    close(fighter(&at_11("Zeri"), &[]).stats.attack_range, 700.0);
}

#[test]
fn a_punch_held_to_its_most_goes_as_far_as_that() {
    let vi = fighter(&at_11("Vi"), &[]);
    close(vi.abilities[Q].dash, 725.0);
}

#[test]
fn a_burst_at_the_start_of_a_key_that_goes_on_stays_short() {
    let olaf = fighter(&at_11("Olaf"), &[]);
    let lasting = |wanted: BoostStat| {
        olaf.abilities[R].packets.iter().find_map(|packet| match packet.effect {
            PacketEffect::Boost { stat, seconds } if stat == wanted => Some(seconds),
            _ => None,
        })
    };
    assert_eq!(lasting(BoostStat::MoveSpeed), Some(1.0));
    assert!(lasting(BoostStat::AttackDamage).is_some_and(|seconds| seconds > 3.0));
}

fn executes_below(made: &Fighter) -> f64 {
    made.effects
        .iter()
        .find_map(|effect| match effect { Effect::Execute { below, .. } => Some(*below), _ => None })
        .expect("an execution")
}

#[test]
fn what_a_passive_lists_by_rank_follows_the_ultimate() {
    let mel = |rank: u8| {
        let ranked = Person { ranks: Some([5, 5, 5, rank]), ..person("Mel", 16) };
        executes_below(&fighter(&ranked, &[]))
    };
    close(mel(3) / mel(1), 120.0 / 84.0);
    close(mel(0), mel(1));
}

fn followed(champion: &str, source: &str) -> Option<Slot> {
    let kits = read_kits().1;
    let during = kits[&gamedata::kit_key(champion)].mechanics.iter().filter_map(|mechanic| match mechanic {
        Mechanic::During { hits, .. } => Some(hits),
        _ => None,
    });
    let found = during.flatten().find(|hit| hit.source.ends_with(source));
    found.unwrap_or_else(|| panic!("{champion} has no {source}")).ranks_of
}

#[test]
fn what_is_copied_from_a_key_follows_the_ranks_of_that_key() {
    assert_eq!(followed("MonkeyKing", "CloneDamageMod"), Some(Slot::W));
    assert_eq!(followed("Yunara", "Calc_RW_Damage"), Some(Slot::W));
    assert_eq!(followed("Yunara", "Calc_Damage"), Some(Slot::Q));
}

/// A key switched on that burns with no end, and waits too long to be switched again, is on to the end.
#[test]
fn what_is_left_burning_lasts_as_long_as_the_fight() {
    let swain = fighter(&at_11("Swain"), &[]);
    let lasting =
        |packet: &combat::Packet| matches!(packet.delivery, Delivery::OverTime { seconds } if seconds == 60.0);
    let drains = &swain.abilities[R].packets;
    assert!(drains.iter().filter(|packet| lasting(packet)).count() >= 2, "{drains:?}");
}

#[test]
fn an_ultimate_that_ranks_by_itself_waits_less_at_each_rank_and_bursts_around() {
    // Of his keys the ultimate is the one that waits longest.
    let r = |level| {
        let keys = fighter(&person("Aphelios", level), &[]).abilities;
        keys.into_iter().max_by(|one, other| one.cooldown.total_cmp(&other.cooldown)).expect("he has keys")
    };
    let (first, second, third) = (r(6), r(11), r(16));
    // 120, 110 and 100 seconds.
    close(second.cooldown / first.cooldown, 110.0 / 120.0);
    close(third.cooldown / first.cooldown, 100.0 / 120.0);
    // It explodes on the first champion it meets: more are caught than a line through them would.
    assert!(matches!(first.shape, Shape::Area { targets } if targets > 2.0), "{:?}", first.shape);
}

#[test]
fn sion_attacks_far_faster_once_dead() {
    let fixed = fighter(&person("Sion", 16), &[]).effects.iter().find_map(|effect| match effect {
        Effect::Rule(Rule::PastDeath { attack_speed, .. }) => *attack_speed,
        _ => None,
    });
    assert_eq!(fixed, Some(1.75));
}
