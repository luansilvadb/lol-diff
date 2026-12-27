//! Who else gets hit: enemies beside the target, all of them, or a target only when on its own. The
//! numbers are the game's, from the values of its files and the words of its tooltips (patch 16.24).

mod common;

use combat::{Aim, Condition, Delivery, Fighter, PacketEffect, Shape};
use common::{at_11, close, fighter, on, triggered};
use fighters::Person;

/// Q at rank 5, E at 3, R at 2 and W at 1.
fn made(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

/// What one of those beside the target takes from a use of the key, and how many of them do.
fn beside(made: &Fighter, key: usize) -> Vec<(f64, f64)> {
    let packets = made.abilities[key].packets.iter();
    let others = packets.filter_map(|packet| match (packet.aim, packet.effect) {
        (Aim::Splash { targets }, PacketEffect::Damage(_)) => Some((on(made, &packet.amount), targets)),
        _ => None,
    });
    others.collect()
}

/// What the target of the key takes from one use.
fn aimed(made: &Fighter, key: usize) -> f64 {
    let packets = made.abilities[key].packets.iter().filter(|packet| packet.aim == Aim::Enemy);
    let hurts = packets.filter(|packet| matches!(packet.effect, PacketEffect::Damage(_)));
    hurts.map(|packet| on(made, &packet.amount)).sum()
}

/// What only a target on its own takes, and how far from it the others have to be.
fn when_alone(made: &Fighter) -> (f64, f64) {
    let found = triggered(made).find_map(|(_, when, does)| match when.as_slice() {
        [Condition::TargetAlone(within)] => Some((on(made, &does.packets[0].amount), *within)),
        _ => None,
    });
    found.expect("something for a target on its own")
}

#[test]
fn an_isolated_target_takes_more_and_any_other_the_plain_blow() {
    // 180 at rank 5, 210% of it with no one of the target's within 375.
    let khazix = made("Khazix");
    close(aimed(&khazix, 0), 180.0);
    let (more, within) = when_alone(&khazix);
    close(180.0 + more, 2.1 * 180.0);
    assert_eq!(within, 375.0);
    // 116 to everyone in the circle of 160, twice that to someone who is alone in it.
    let karthus = made("Karthus");
    close(aimed(&karthus, 0), 116.0);
    let (more, within) = when_alone(&karthus);
    close(116.0 + more, 232.0);
    assert_eq!((within, karthus.abilities[0].shape), (160.0, Shape::Area { targets: 2.5 }));
}

#[test]
fn the_ultimate_that_crosses_the_map_hits_everyone() {
    let karthus = made("Karthus");
    assert_eq!(karthus.abilities[3].shape, Shape::Everyone);
    close(aimed(&karthus, 3), 350.0);
}

#[test]
fn missiles_and_shots_go_to_one_target_at_a_time() {
    // Six missiles of 95, those past the first on the same enemy worth 25%.
    let kaisa = made("Kaisa");
    assert_eq!(kaisa.abilities[0].shape, Shape::Single);
    close(aimed(&kaisa, 0), 95.0 * (1.0 + 5.0 * 0.25));
    assert_eq!(beside(&kaisa, 0), vec![(95.0 * 0.75, 1.5)]);
    assert_eq!(made("Urgot").abilities[1].shape, Shape::Single);
}

/// The share of the attack damage that goes to `others` beside the target while a key lasts.
fn on_attacks(champion: &str, others: f64) -> f64 {
    let made = made(champion);
    let mut packets = made.abilities.iter().flat_map(|ability| &ability.packets);
    let lasting = |delivery| matches!(delivery, Delivery::OnAttacks { .. });
    let found = packets.find(|packet| lasting(packet.delivery) && packet.aim == Aim::Splash { targets: others });
    let amount = on(&made, &found.unwrap_or_else(|| panic!("{champion}: nothing beside the target")).amount);
    amount / (made.stats.base_attack_damage + made.stats.bonus_attack_damage)
}

#[test]
fn attacks_that_bounce_pierce_or_spread_reach_who_is_beside() {
    let shares = [
        ("Yunara", 1.5, 0.3),
        // Rank 1.
        ("Sivir", 1.5, 0.4),
        ("Zeri", 1.5, 0.4),
        // The second in the way takes a tenth less.
        ("Twitch", 0.5, 0.9),
        ("Nilah", 1.0, 1.0),
    ];
    for (champion, others, by_hand) in shares {
        let share = on_attacks(champion, others);
        assert!((share - by_hand).abs() < 1.0e-6, "{champion}: {share}");
    }
}

#[test]
fn blows_that_burst_around_their_target_hurt_the_others() {
    // Chain of the blast and the orb: 155 at rank 5, 70% more at rank 2 of the ultimate.
    let ryze = made("Ryze");
    let jumped: f64 = beside(&ryze, 2).iter().map(|(amount, _)| amount).sum();
    close(jumped, 155.0 * 1.7);
    // The one frozen and those around take the same 250.
    let lissandra = made("Lissandra");
    assert_eq!((aimed(&lissandra, 3), beside(&lissandra, 3)), (250.0, vec![(250.0, 1.5)]));
    // The ring of ice is 275 wide.
    assert_eq!(lissandra.abilities[1].range, 275.0);
    // Only the first the arrow meets takes all of it.
    let caitlyn = made("Caitlyn");
    close(beside(&caitlyn, 0)[0].0, 0.6 * aimed(&caitlyn, 0));
}

#[test]
fn the_first_two_tiers_of_smolder_open_with_the_count_of_the_match() {
    let blows = |stacks: f64| {
        let counters = vec![("DragonPractice".to_string(), stacks)];
        let made = fighter(&Person { counters, ..at_11("Smolder") }, &[]);
        let all = beside(&made, 0);
        let sum = |targets: f64| all.iter().filter(|(_, n)| *n == targets).map(|(amount, _)| amount).sum::<f64>();
        (aimed(&made, 0), sum(1.5), sum(0.5))
    };
    let (_, around, behind) = blows(24.0);
    assert_eq!((around, behind), (0.0, 0.0));
    let (whole, around, behind) = blows(25.0);
    close(around, whole);
    assert_eq!(behind, 0.0);
    let (whole, around, behind) = blows(125.0);
    close(around, whole);
    close(behind, 0.5 * whole);
}
