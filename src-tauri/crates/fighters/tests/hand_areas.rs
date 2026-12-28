//! How far around what helps several people reaches, how long it takes to land, and what waits
//! before it comes back. The figures are the game's, read off the sheets; the ones here are from the
//! wiki (patch 16.24).

mod common;

use combat::{Ability, Effect, Fighter, PacketEffect, Rule};
use common::{close, fighter, person};
use fighters::{prepare, Person};

fn in_team(champion: &str, items: &[&str]) -> Fighter {
    fighter(&Person { alone: false, ..person(champion, 16) }, items)
}

/// The button of the one item held.
fn button(champion: &str, name: &str) -> Ability {
    in_team(champion, &[name]).abilities.last().expect("the button").clone()
}

#[test]
fn a_button_that_helps_a_team_reaches_so_far_and_lands_so_late() {
    // Put anywhere within 5500, it heals within 550 of there 2.5 s later.
    let redemption = button("Lulu", "Redemption");
    assert_eq!((redemption.range, redemption.width, redemption.lands_after), (5500.0, 550.0, 2.5));
    // Opens around whoever wears it, at once.
    let locket = button("Lulu", "Locket of the Iron Solari");
    assert_eq!((locket.width, locket.lands_after), (850.0, 0.0));
    let shurelya = button("Lulu", "Shurelya's Battlesong");
    assert_eq!((shurelya.width, shurelya.lands_after), (1000.0, 0.0));
    // One ally in reach, and no area at all.
    let mikael = button("Lulu", "Mikael's Blessing");
    assert_eq!((mikael.range, mikael.width, mikael.lands_after), (650.0, 0.0, 0.0));
}

#[test]
fn keys_that_help_a_team_reach_so_far() {
    let reach = |champion: &str, key: usize| {
        let key = in_team(champion, &[]).abilities[key].clone();
        (key.range, key.width)
    };
    // Around whoever casts it, which no range says.
    for (champion, key, within) in [("Kindred", 3, 530.0), ("Taric", 3, 400.0), ("Milio", 3, 700.0)] {
        assert_eq!(reach(champion, key), (0.0, within), "{champion}");
    }
    // This one also throws back whoever is within its range.
    assert_eq!(reach("Janna", 3), (725.0, 725.0));
    // Along a line it reaches whoever stands on it, however wide the line.
    assert_eq!(reach("Lux", 1), (1150.0, 0.0));
}

#[test]
fn cosmic_radiance_takes_its_time() {
    let taric = in_team("Taric", &[]);
    assert_eq!(taric.abilities[3].lands_after, 2.5);
    assert!(taric.abilities[..2].iter().all(|ability| ability.lands_after == 0.0));
    // His stun bursts a second after the beam is drawn.
    assert_eq!(taric.abilities[2].lands_after, 1.0);
}

#[test]
fn what_goes_off_by_itself_opens_around_its_owner() {
    let given = |made: &Fighter| {
        let several = |packet: &combat::Packet| matches!(packet.aim, combat::Aim::Ally(combat::AllyPick::Others));
        made.effects.iter().find_map(|effect| match effect {
            Effect::Triggered { does, .. } if does.packets.iter().any(several) => Some((does.range, does.width)),
            _ => None,
        })
    };
    // Alistar's roar heals the allies within 950 of him.
    assert_eq!(given(&in_team("Alistar", &[])), Some((0.0, 950.0)));
}

/// The wait of the first effect `of` knows.
fn waits(made: &Fighter, of: impl Fn(&Effect) -> Option<f64>) -> f64 {
    made.effects.iter().find_map(of).expect("the effect")
}

#[test]
fn what_saves_a_life_waits_its_whole_time() {
    let revives = |effect: &Effect| match effect {
        Effect::Revive { cooldown, .. } | Effect::Rule(Rule::Hatch { cooldown, .. }) => Some(*cooldown),
        _ => None,
    };
    let lifeline = |effect: &Effect| match effect {
        Effect::Lifeline { cooldown, .. } => Some(*cooldown),
        _ => None,
    };
    let stasis = |effect: &Effect| if let Effect::Stasis { cooldown, .. } = effect { Some(*cooldown) } else { None };
    let shield = |effect: &Effect| match effect {
        Effect::SpellShield { cooldown, .. } => Some(*cooldown),
        _ => None,
    };
    close(waits(&in_team("Jinx", &["Guardian Angel"]), revives), 300.0);
    close(waits(&in_team("Lux", &["Zhonya's Hourglass"]), stasis), 120.0);
    close(waits(&in_team("Darius", &["Sterak's Gage"]), lifeline), 90.0);
    close(waits(&in_team("Zed", &["Edge of Night"]), shield), 40.0);
    close(waits(&in_team("Anivia", &[]), revives), 240.0);
    close(waits(&in_team("Blitzcrank", &[]), lifeline), 90.0);
}

/// Haste of the items shortens what a key gives, never what an item or a passive does.
#[test]
fn haste_shortens_the_wait_of_a_key_and_not_of_a_passive() {
    let revives = |champion: &str, items: &[&str]| {
        let revive = |effect: &Effect| match effect {
            Effect::Revive { cooldown, .. } | Effect::Rule(Rule::Hatch { cooldown, .. }) => Some(*cooldown),
            _ => None,
        };
        waits(&in_team(champion, items), revive)
    };
    let haste = in_team("Zilean", &["Cosmic Drive"]).stats.ability_haste;
    assert!(haste > 0.0);
    // Half of the uses go to an ally, so his own comes half as often.
    close(revives("Zilean", &["Cosmic Drive"]), 2.0 * 60.0 * 100.0 / (100.0 + haste));
    close(revives("Anivia", &["Cosmic Drive"]), 240.0);
    close(revives("Jinx", &["Guardian Angel", "Cosmic Drive"]), 300.0);
}

fn viktor(level: u8, fragments: Option<f64>) -> Fighter {
    let counters = fragments.map(|count| ("HexFragments".into(), count)).into_iter().collect();
    fighter(&Person { counters, ..person("Viktor", level) }, &[])
}

#[test]
fn viktor_improves_his_keys_as_the_match_goes_on() {
    // Nothing yet, then a key at each hundred.
    let packets = |made: &Fighter| made.abilities.iter().map(|ability| ability.packets.len()).sum::<usize>();
    let steps: Vec<usize> = [0.0, 100.0, 200.0, 300.0].map(|n| packets(&viktor(16, Some(n)))).to_vec();
    assert!(steps[3] > steps[0], "{steps:?}");
    // Nobody says how many: late in a match he has them all, and early none.
    assert_eq!(viktor(16, None).abilities, viktor(16, Some(300.0)).abilities);
    assert_eq!(viktor(3, None).abilities, viktor(3, Some(0.0)).abilities);
    // The burst E leaves behind: 40% of the ability power and more at each rank.
    let hurts = |made: &Fighter| {
        let packets = made.abilities[2].packets.iter();
        packets.filter(|packet| matches!(packet.effect, PacketEffect::Damage(_))).count()
    };
    assert_eq!((hurts(&viktor(16, Some(0.0))), hurts(&viktor(16, Some(300.0)))), (1, 2));
}

#[test]
fn kaisa_evolves_with_what_she_holds() {
    let who = person("Kaisa", 16);
    let volley = |items: &[&str]| {
        let made = fighter(&who, items);
        made.abilities[0].packets.iter().map(|packet| packet.amount.flat).sum::<f64>()
    };
    let told = prepare(common::sheets(), &who).expect("a sheet");
    assert!(told.with(&[]).abilities.len() >= 4);
    // Twelve missiles in the place of six from 100 bonus attack damage.
    let (plain, evolved) = (volley(&[]), volley(&["Infinity Edge", "Bloodthirster", "The Collector"]));
    assert!(evolved > 1.4 * plain, "{evolved} against {plain}");
}
