//! Every number of what follows a cast: its channel and its recasts.

mod common;

use combat::{Ability, Channel, Channeled, Delivery, Recast};
use common::coverage::{all_matter, bruiser, duel, kite, mine, Case, Proof};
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
        combat::Effect::OnHit(combat::Strike::new(
            combat::DamageType::True,
            combat::Formula::flat(60.0),
        )),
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

#[test]
fn every_part_of_how_a_cast_is_held_matters() {
    // Hurts over some seconds a foe that stuns meanwhile, and that my short arm has to walk after.
    let mut base = kite();
    base.0[0].stats.attack_range = 125.0;
    base.1 = duel().1;
    base.0[0].abilities[0].cast_time = 1.0;
    base.0[0].abilities[0].packets[0].delivery = Delivery::OverTime { seconds: 3.0 };
    // And some at once, which may be kept for its end.
    let at_once = hurt(combat::DamageType::True, 100.0);
    base.0[0].abilities[0].packets.push(at_once);
    // What it holds the foe with ends with it, where it is kept up so.
    base.0[0].abilities[0].controls = vec![combat::Control {
        kind: combat::ControlKind::Airborne,
        seconds: 3.0,
    }];
    let all = Channeled {
        after: 2.0,
        stands: true,
        breaks: true,
        tethers: true,
        at_end: true,
    };
    let cases = fields!(Channeled:
        after => Channeled { after: 0.0, ..all },
        stands => Channeled { stands: false, ..all },
        breaks => Channeled { breaks: false, ..all },
        tethers => Channeled { tethers: false, ..all },
        at_end => Channeled { at_end: false, ..all },
    );
    let proofs: Vec<Proof> = cases
        .into_iter()
        .map(|(name, without)| {
            let held = |how| ability(&name, &base, move |a| a.channeled = how).2;
            (name.clone(), held(without), held(all))
        })
        .collect();
    all_matter(&proofs);
}
