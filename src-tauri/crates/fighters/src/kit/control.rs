//! Stuns, slows and the rest, as the simulator tells them apart.

use combat::{Aim, Control, ControlKind as To, DamageType, Delivery, Formula, Packet, PacketEffect, Slow, Term};
use gamedata::kit::{self, ControlKind as Kind};

use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::left_out::{LeftOut, Why};

#[derive(Clone, Debug, Default)]
pub(crate) struct Held {
    pub controls: Vec<Control>,
    pub slows: Vec<Slow>,
    /// Seconds for which they hit their own team.
    turned: f64,
}

/// What `controls` do to whom they land on; the ones that need something else are written down.
pub(crate) fn held(ctx: &Ctx, from: &str, controls: &[kit::Control], rank: u8) -> Held {
    let mut out = Held::default();
    for control in controls {
        let named = format!("{:?}", control.kind);
        let given = number(ctx, &control.duration, rank);
        if control.conditional {
            ctx.note(|| LeftOut::new(from, named, Why::Conditional, given));
            continue;
        }
        let thrown = matches!(control.kind, Kind::KnockUp | Kind::KnockBack | Kind::Pull);
        // A drag the game does not time happens within the stun of the same key.
        if control.kind == Kind::Pull && given <= 0.0 && controls.iter().any(|c| c.kind == Kind::Stun && !c.conditional) {
            continue;
        }
        let seconds = match given {
            none if none <= 0.0 && thrown => guess::DISPLACED_SECONDS,
            long if long > guess::LONGEST_DISPLACEMENT && thrown => {
                ctx.note(|| LeftOut::new(from, format!("{named} that long"), Why::Guessed, long));
                guess::DISPLACED_SECONDS
            }
            given => given,
        };
        if seconds <= 0.0 {
            ctx.note(|| LeftOut::new(from, named, Why::Unresolved, 0.0));
            continue;
        }
        add(ctx, control, rank, seconds, &mut out);
    }
    out
}

fn add(ctx: &Ctx, control: &kit::Control, rank: u8, seconds: f64, out: &mut Held) {
    let mut hold = |kind| out.controls.push(Control { kind, seconds });
    match control.kind {
        Kind::Stun | Kind::Charm | Kind::Fear | Kind::Taunt => hold(To::Stun),
        Kind::Sleep => hold(To::Sleep),
        Kind::KnockUp | Kind::KnockBack | Kind::Pull | Kind::Suppress => hold(To::Airborne),
        Kind::Root => hold(To::Root),
        Kind::Silence => hold(To::Silence),
        // Whoever goes berserk hits what is nearest, and beside its team that is one of its own.
        Kind::Berserk => {
            hold(To::Silence);
            if !ctx.who.alone {
                hold(To::Disarm);
                out.turned = seconds;
            }
        }
        Kind::Ground => hold(To::Ground),
        Kind::Disarm | Kind::Blind => hold(To::Disarm),
        Kind::Polymorph => {
            hold(To::Silence);
            hold(To::Disarm);
        }
        Kind::Slow | Kind::Drowsy => {
            let share = control.strength.as_ref().map_or(0.0, |strength| number(ctx, strength, rank));
            if share > 0.0 {
                out.slows.push(Slow { share: share.min(0.99), seconds });
            }
        }
    }
}

/// The attacks somebody makes in `seconds`, on the one beside it. As hard and as often as ever: the
/// attack speed some texts add is left out, for the time it takes to get there.
fn on_its_own(seconds: f64) -> Packet {
    let attacks = (combat::Stat::AttackSpeed, combat::Scope::Total, true);
    let each = Term {
        coef: seconds,
        stat: combat::Stat::AttackDamage,
        scope: combat::Scope::Total,
        target: true,
        times: Some(attacks),
    };
    Packet {
        effect: PacketEffect::Damage(DamageType::Physical),
        amount: Formula { terms: vec![each], ..Formula::default() },
        delivery: Delivery::OverTime { seconds },
        aim: Aim::Splash { targets: 1.0 },
        crit: false,
    }
}

impl Held {
    pub fn is_empty(&self) -> bool {
        self.controls.is_empty() && self.slows.is_empty()
    }

    pub fn crowd(self) -> combat::Crowd {
        combat::Crowd { controls: self.controls, slows: self.slows }
    }

    pub fn join(self, ability: &mut combat::Ability) {
        ability.controls.extend(self.controls);
        ability.slows.extend(self.slows);
        if self.turned > 0.0 {
            ability.packets.push(on_its_own(self.turned));
        }
    }
}
