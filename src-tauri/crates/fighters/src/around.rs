//! Where help for several people opens: around whoever gives it, or where it is put.

use combat::{Ability, Aim, AllyPick, Packet};

/// A radius this much shorter than the range is still all the range there is: the game writes the
/// two of one circle a few units apart.
const ONE_CIRCLE: f64 = 1.1;

fn several(packet: &Packet) -> bool {
    matches!(packet.aim, Aim::Ally(AllyPick::All | AllyPick::Others))
}

fn only_helps(does: &Ability) -> bool {
    let friendly = |packet: &Packet| matches!(packet.aim, Aim::Caster | Aim::Ally(_));
    does.packets.iter().all(friendly) && does.controls.is_empty() && does.slows.is_empty() && does.on_hit <= 0.0
}

/// The simulator puts an area anywhere in range, and around the owner what has none. Something set
/// off by itself opens around the owner, unless it has a range as well.
pub(crate) fn set_off(does: &mut Ability, placed: bool) {
    if !placed && does.width > 0.0 && does.packets.iter().any(several) && only_helps(does) {
        does.range = 0.0;
    }
}

/// A key whose range is its radius opens around the champion too. What goes along a line has a width
/// that is no radius: it gets to whoever is within its range.
pub(crate) fn pressed(does: &mut Ability, along_a_line: bool) {
    if !does.packets.iter().any(several) || does.aimed {
        return;
    }
    if along_a_line {
        does.width = 0.0;
    } else {
        set_off(does, does.range > ONE_CIRCLE * does.width);
    }
}

#[cfg(test)]
mod tests {
    use combat::{Formula, PacketEffect};

    use super::*;

    fn heals(aim: Aim, range: f64, width: f64) -> Ability {
        let packets = vec![crate::kit::packet(PacketEffect::Heal, Formula::flat(1.0), aim)];
        Ability { packets, range, width, ..Default::default() }
    }

    #[test]
    fn a_circle_as_wide_as_its_range_opens_around_its_owner() {
        let all = Aim::Ally(AllyPick::All);
        let read = |mut key: Ability, line: bool| {
            pressed(&mut key, line);
            (key.range, key.width)
        };
        assert_eq!(read(heals(all, 1000.0, 1000.0), false), (0.0, 1000.0));
        // Thrown farther than it is wide, along a line, or for one ally only.
        assert_eq!(read(heals(all, 5500.0, 550.0), false), (5500.0, 550.0));
        assert_eq!(read(heals(all, 1150.0, 220.0), true), (1150.0, 0.0));
        assert_eq!(read(heals(Aim::Ally(AllyPick::Neediest), 600.0, 600.0), false), (600.0, 600.0));
    }
}
