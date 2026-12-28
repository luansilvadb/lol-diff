//! Lowers the healing that follows damage: `Rule::Heals`, what a cast gives back of the damage
//! taken, and the heals of an ability that are a share of damage it only does later.

use super::amount::Amount;
use super::lower::Against;
use super::payload::{Bundle, Payload};
use super::sanitize::{number, positive, share};
use crate::input::{Counted, GivesBack, Heals};

/// The healing of a fighter beside life steal and omnivamp.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mending {
    /// Share of the damage of the abilities.
    pub abilities: f64,
    /// Share of what the stacks held deal, before resistances.
    pub stacks: f64,
    pub burning: Vec<Warming>,
}

/// Heals while something that was set off burns.
#[derive(Clone, Debug)]
pub(crate) struct Warming {
    pub applied: Counted,
    pub seconds: f64,
    pub each: Amount,
    pub further: f64,
}

pub(crate) fn lower(heals: &Heals, ctx: &Against, mending: &mut Mending) {
    match heals {
        Heals::Abilities { share: of } => mending.abilities += share(*of),
        Heals::Stacks { share: of } => mending.stacks += share(*of),
        Heals::Burning {
            applied,
            seconds,
            each,
            further,
        } => mending.burning.push(Warming {
            applied: *applied,
            seconds: number(*seconds, 0.25, 120.0),
            each: ctx.amount(each),
            further: share(*further),
        }),
    }
}

/// The window runs out by the clock, as the cooldown that brings it back does: left as written, in
/// a large fight it would cover that many times more of the damage.
pub(crate) fn kept(raw: GivesBack, ctx: &Against) -> GivesBack {
    GivesBack {
        seconds: ctx.felt(number(raw.seconds, 0.25, 60.0)),
        first: share(raw.first),
        first_seconds: ctx.felt(number(raw.first_seconds, 0.0, 60.0)),
        share: share(raw.share),
        most: positive(raw.most),
        back: share(raw.back),
    }
}

/// A heal that is a share of the damage dealt heals by none where there is none yet. Each part of
/// the ability that only does its damage later takes the share of it; a use with none at once
/// takes the whole heal to the first that has some.
pub(crate) fn follow(payload: &mut Payload, hits_at_once: bool) {
    let at_once = hits_at_once || deals(&payload.now);
    let own = payload.now.own.as_mut();
    let Some(heal) = own.and_then(|own| own.heal.take_if(|heal| heal.of_dealt != 0.0)) else {
        return;
    };
    let dealt = Amount {
        of_dealt: heal.of_dealt,
        ..Amount::default()
    };
    let mut whole = Some(heal);
    if at_once {
        if let Some(own) = payload.now.own.as_mut() {
            own.heal = whole.take();
        }
    }
    let attacks = payload.attacks.max(1.0);
    let later = [
        (&mut payload.next, attacks),
        (&mut payload.lasting, 1.0),
        (&mut payload.over, 1.0),
    ];
    for (bundle, times) in later {
        if !deals(bundle) {
            continue;
        }
        let heal = match whole.take() {
            // The flat part is one use's, which its attacks share.
            Some(heal) => Amount {
                of_dealt: heal.of_dealt,
                ..heal.scaled(1.0 / times)
            },
            None => dealt,
        };
        let own = bundle.own.get_or_insert_default();
        match own.heal.as_mut() {
            Some(known) => known.add(&heal, 1.0),
            None => own.heal = Some(Box::new(heal)),
        }
    }
    // With no damage anywhere it stays where it was written.
    if let Some(heal) = whole {
        payload.now.own.get_or_insert_default().heal = Some(heal);
    }
}

fn deals(bundle: &Bundle) -> bool {
    !bundle.damage.is_empty() || bundle.wide.iter().any(|wide| !wide.damage.is_empty())
}
