//! Champions that heal by what their keys deal, the sums made by hand against 3000 health and 50
//! magic resistance.

use combat::{simulate_explained, Ability, Effect, Fighter, PacketEffect, Scene, Source, Stats};
use fighters::{prepare, worth, Person};

use crate::common::{at_11, close, fighter, on, person, sheets, target, triggered};

fn healed(made: &Fighter, ability: &Ability) -> f64 {
    let heals = ability.packets.iter().filter(|packet| packet.effect == PacketEffect::Heal);
    heals.map(|packet| on(made, &packet.amount)).sum()
}

#[test]
fn the_heals_of_gwen_are_shares_of_what_got_past_magic_resistance() {
    let made = fighter(&at_11("Gwen"), &[]);
    assert_eq!(made.stats.ability_power, 0.0);
    // A cut asks 1% of 3000, 30, and 67% of what gets past 50 magic resistance comes back: 13.4.
    let cut = 30.0 * 0.67 * 100.0 / 150.0;
    let passive = made.effects.iter().find_map(|effect| match effect {
        Effect::Triggered { does, .. } if healed(&made, does) > 0.0 => Some(healed(&made, does)),
        _ => None,
    });
    close(passive.expect("a heal with each attack"), cut);
    // Six cuts of Q at most, nine needles of R: what the two keys ask is cut the same way.
    close(healed(&made, &made.abilities[0]), 6.0 * cut);
    close(healed(&made, &made.abilities[3]), 9.0 * cut);
    assert!(triggered(&made).count() > 0);
}

#[test]
fn each_cut_of_gwen_restores_up_to_a_maximum() {
    let made = fighter(&at_11("Gwen"), &["Rabadon's Deathcap"]);
    let power = made.stats.ability_power;
    assert!(power > 0.0, "{power}");
    // 12 to 40 by level, ten of its seventeen steps behind at 11, and 7% of ability power.
    let most = 12.0 + 10.0 * 28.0 / 17.0 + 0.07 * power;
    // Far more health than any cut needs to restore that much.
    let huge = Stats { health: 50_000.0, ..target() };
    let healed = |ability: &Ability| -> f64 {
        let heals = ability.packets.iter().filter(|packet| packet.effect == PacketEffect::Heal);
        heals.map(|packet| worth(&packet.amount, &made.stats, &huge)).sum()
    };
    let passive = triggered(&made).map(|(_, _, does)| healed(does)).find(|found| *found > 0.0);
    close(passive.expect("a heal with each attack"), most);
    close(healed(&made.abilities[0]), 6.0 * most);
    close(healed(&made.abilities[3]), 9.0 * most);
    // In a fight too: ten times the health on the other side restores no more.
    let [big, bigger] = [50_000.0, 500_000.0].map(|health| q_alone("Gwen", Stats { health, ..target() }));
    assert!(bigger.0 > 5.0 * big.0, "{bigger:?} {big:?}");
    close(bigger.1, big.1);
}

#[test]
fn rhaast_heals_a_share_of_the_health_of_whom_he_bursts_out_of() {
    let late = Person { minute: 30.0, ..person("Kayn", 16) };
    let made = fighter(&late, &["Black Cleaver", "Sterak's Gage"]);
    let bonus = made.stats.bonus_attack_damage;
    assert!(bonus > 0.0, "{bonus}");
    // 11.25% and 7.5% more for each 100 bonus attack damage, of maximum health and not of what gets
    // past armor: the damage is 15% and 10% more, three quarters of which this is.
    let r = &made.abilities[3];
    close(healed(&made, r), (0.1125 + 0.00075 * bonus) * 3000.0);
}

/// What the champion's Q alone dealt and restored against someone of these numbers.
fn q_alone(champion: &str, foe: Stats) -> (f64, f64) {
    let mut me = fighter(&at_11(champion), &[]);
    me.abilities.truncate(1);
    me.effects.clear();
    (me.stats.health, me.current_health) = (100_000.0, Some(50_000.0));
    let foe = Fighter { stats: foe, ..Fighter::default() };
    let (_, parts) = simulate_explained(Scene::TeamFight, &[me], &[foe]).expect("a duel");
    let of_q = parts.iter().filter(|part| part.mine && part.source == Source::Ability(0));
    of_q.fold((0.0, 0.0), |(dealt, back), part| (dealt + part.damage, back + part.aid))
}

#[test]
fn a_skill_shot_restores_by_how_often_it_lands() {
    let walking = |move_speed| Stats { health: 1_000_000.0, move_speed, ..target() };
    let [slow, fast] = [300.0, 550.0].map(|speed| q_alone("Soraka", walking(speed)));
    assert!(fast.0 < 0.9 * slow.0, "{fast:?} {slow:?}");
    // It comes back over 2.5 s, which a fight that ends weighs a little apart from the damage.
    let (healed, hurt) = (fast.1 / slow.1, fast.0 / slow.0);
    assert!((healed - hurt).abs() < 0.03, "{healed} {hurt}");
    // What is paid out while it is still being cast comes before any hit (Briar, Yuumi), and what an
    // area put down gives is for standing in it (Smolder).
    for (name, key, by_hitting) in [("DrMundo", "Q", true), ("Briar", "E", false), ("Yuumi", "R", false), ("Smolder", "R", false)] {
        let (made, from) = prepare(sheets(), &at_11(name)).expect("a sheet").explained(&[]);
        let place = from.abilities.iter().position(|one| *one == key).expect("the key is cast");
        assert_eq!(made.abilities[place].heals_on_hit, by_hitting, "{name} {key}");
    }
}
