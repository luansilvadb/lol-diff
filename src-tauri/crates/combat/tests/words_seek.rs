//! What does more to those who carry a tag looks for them.

mod common;

use combat::{
    Ability, Aim, Condition, Counted, DamageType, Effect, Event, Fighter, PacketEffect, Tag,
};
use common::dummy::{all_of, dummy, gunner, instant_bolt, packet, stretch};

/// What a bolt does on top to the poisoned, with `enemies` to choose from and one of them poisoned
/// at a time by the key before it.
fn on_the_poisoned(enemies: usize) -> f64 {
    let lasts = 10.0 * stretch(1.0 + enemies as f64);
    let mut mine = gunner(1.0);
    let left = PacketEffect::Tag {
        tag: Tag::Poisoned,
        seconds: lasts,
    };
    let mut poison = instant_bolt(0.0, lasts);
    poison.packets = vec![packet(left, 0.0, Aim::Enemy)];
    mine.abilities.push(poison);
    let mut more = mine.clone();
    more.effects.push(Effect::Triggered {
        on: Event::Counted(Counted::ability(0)),
        when: vec![Condition::Tagged { tag: Tag::Poisoned }],
        does: Box::new(Ability {
            packets: vec![packet(
                PacketEffect::Damage(DamageType::True),
                100.0,
                Aim::Enemy,
            )],
            range: 5000.0,
            ..Ability::default()
        }),
    });
    let crowd = vec![dummy(); enemies];
    let dealt = |fighter: Fighter| {
        let done = all_of(&[fighter], &crowd);
        done.mine[0].damage_dealt
    };
    dealt(more) / dealt(mine) - 1.0
}

#[test]
fn what_hurts_the_tagged_more_goes_for_them() {
    let alone = on_the_poisoned(1);
    let among_five = on_the_poisoned(5);
    // One of the five carries it, and a hit at random would find that one a fifth of the time.
    assert!(
        among_five > 0.75 * alone && among_five < 1.05 * alone,
        "alone {alone:.2}, among five {among_five:.2}"
    );
}
