//! Taking one way of mattering away from a fighter, and leaving it all the others.

use coach::clashes::{without, Channel};
use combat::{
    Ability, Aim, AllyPick, BoostStat, Control, ControlKind, Effect, Fighter, Formula, Packet,
    PacketEffect, Scope, Shape, Slow, Stat, StateKind,
};

fn packet(effect: PacketEffect, aim: Aim) -> Packet {
    Packet {
        effect,
        amount: Formula::flat(50.0),
        delivery: combat::Delivery::Instant,
        aim,
        crit: false,
    }
}

/// Someone who has something of every channel.
fn everything() -> Fighter {
    let mut fighter = Fighter::default();
    let stats = &mut fighter.stats;
    (stats.health, stats.attack_range, stats.move_speed) = (2000.0, 550.0, 360.0);
    (stats.life_steal, stats.lethality) = (0.1, 10.0);
    let boost = |stat| PacketEffect::Boost { stat, seconds: 2.0 };
    let shield = PacketEffect::Shield {
        seconds: 2.0,
        magic_only: false,
    };
    let state = PacketEffect::State {
        kind: StateKind::Stasis,
        seconds: 2.0,
    };
    let all = Aim::Ally(AllyPick::All);
    let mut hit = packet(PacketEffect::Damage(combat::DamageType::True), Aim::Enemy);
    hit.amount = Formula::flat(50.0).plus_target(Stat::Health, Scope::Total, 0.1);
    fighter.abilities = vec![Ability {
        shape: Shape::Area { targets: 3.0 },
        on_hit: 1.0,
        dash: 300.0,
        range: 600.0,
        slows: vec![Slow {
            share: 0.3,
            seconds: 1.0,
        }],
        controls: vec![Control {
            kind: ControlKind::Stun,
            seconds: 1.0,
        }],
        packets: vec![
            hit,
            packet(PacketEffect::Heal, Aim::Caster),
            packet(shield, Aim::Caster),
            packet(shield, all),
            packet(boost(BoostStat::Damage), all),
            packet(state, Aim::Caster),
        ],
        ..Ability::default()
    }];
    fighter.effects = vec![Effect::Execute {
        below: 0.05,
        ability: None,
    }];
    fighter
}

#[test]
fn a_channel_goes_and_the_others_stay() {
    let whole = everything();
    for channel in Channel::ALL {
        let bare = without(&whole, channel, false);
        assert_ne!(bare, whole, "{}", channel.name());
        // Taken away again there is nothing more to take.
        let again = without(&bare, channel, false);
        assert_eq!(again, bare, "{}", channel.name());
        let (one, other) = (&bare.abilities[0], &whole.abilities[0]);
        assert_eq!(one.slows.is_empty(), channel == Channel::Slow);
        assert_eq!(one.controls.is_empty(), channel == Channel::Control);
        assert_eq!(one.dash == other.dash, channel != Channel::Speed);
        assert_eq!(one.shape == other.shape, channel != Channel::Area);
        assert_eq!(one.on_hit == other.on_hit, channel != Channel::OnHit);
        assert_eq!(bare.effects.is_empty(), channel == Channel::Execute);
    }
    // What is for everyone is still for its caster; with nobody else there it is all its own.
    let kept = without(&whole, Channel::AllyAid, false);
    let own = |one: &Fighter| {
        let packets = one.abilities[0].packets.iter();
        packets.filter(|p| p.aim == Aim::Caster).count()
    };
    assert_eq!(own(&kept), own(&whole) + 1);
    assert_eq!(without(&whole, Channel::AllyAid, true), whole);
}
