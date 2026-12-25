//! Every number of what follows a cast: its channel and its recasts.

mod common;

use combat::{Ability, Channel, Recast};
use common::coverage::{all_matter, bruiser, duel, mine, Case, Proof};
use common::dummy::instant_bolt;
use common::hurt;

/// A change to the ability that deals my damage.
fn ability(name: &str, base: &Case, change: impl Fn(&mut Ability)) -> Proof {
    mine(name, base, |f| change(&mut f.abilities[0]))
}

#[test]
fn every_field_of_a_channel_and_a_recast_matters() {
    let mut base = duel();
    base.0[0] = common::dummy::with(
        bruiser(),
        combat::Effect::OnHit {
            kind: combat::DamageType::True,
            damage: combat::Formula::flat(60.0),
        },
    );
    base.0[0].abilities[0] = instant_bolt(20.0, 8.0);
    base.0[0].abilities[0].channel = Some(Channel {
        seconds: 2.0,
        per_second: 3.0,
        on_hit: 0.0,
        replaces_attacks: false,
    });
    base.0[0].abilities[0].recast = Some(Recast {
        times: 1,
        packets: vec![hurt(combat::DamageType::True, 20.0)],
    });
    let channel = |name: &str, change: fn(&mut Channel)| {
        ability(name, &base, move |a| {
            if let Some(channel) = &mut a.channel {
                change(channel);
            }
        })
    };
    let recast = |name: &str, change: fn(&mut Recast)| {
        ability(name, &base, move |a| {
            if let Some(recast) = &mut a.recast {
                change(recast);
            }
        })
    };
    all_matter(&[
        channel("seconds", |c| c.seconds = 6.0),
        channel("per second", |c| c.per_second = 8.0),
        channel("on hit", |c| c.on_hit = 1.0),
        channel("replaces attacks", |c| c.replaces_attacks = true),
        recast("times", |r| r.times = 4),
        recast("recast packets", |r| {
            r.packets.push(hurt(combat::DamageType::True, 100.0))
        }),
    ]);
}
