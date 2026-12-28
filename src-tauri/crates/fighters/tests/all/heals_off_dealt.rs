//! Champions that heal by what their keys deal, the sums made by hand against 3000 health and 50
//! magic resistance.

use combat::{Ability, Effect, Fighter, PacketEffect};
use fighters::Person;

use crate::common::{at_11, close, fighter, on, person, triggered};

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
