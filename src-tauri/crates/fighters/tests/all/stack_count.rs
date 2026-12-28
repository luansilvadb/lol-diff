//! The damage and the thresholds see the same stacks, whatever the haste: whoever farmed them fights
//! as whoever was told the count the damage shows.

use combat::{Aim, Fighter, PacketEffect};
use fighters::{prepare, Person};
use gamedata::kit::Mechanic;

use super::common::{close, each, item, on, person, read_kits, sheets};

/// Components that give 5 of haste and nothing else: none of it, and a hundred.
const MOTES: [usize; 2] = [0, 20];

/// Below every threshold, to tell which figures the stacks are in.
const FEW: f64 = 20.0;

fn made(who: &Person, motes: usize) -> Fighter {
    let held = vec![item("Glowing Mote"); motes];
    prepare(sheets(), who).expect("a sheet").with(&held)
}

/// What each key deals to whom it is aimed at, figure by figure.
fn figures(made: &Fighter) -> Vec<f64> {
    let dealt =
        |packet: &&combat::Packet| packet.aim == Aim::Enemy && matches!(packet.effect, PacketEffect::Damage(_));
    let each = made.abilities.iter().flat_map(|key| key.packets.iter().filter(dealt));
    each.map(|packet| on(made, &packet.amount)).collect()
}

/// Where the first figure that grows with the stacks is, with what it is with none and with a few.
fn scale(who: &Person, name: &str, motes: usize) -> Option<(usize, f64, f64)> {
    let told = |count: f64| {
        let counters = vec![(name.to_string(), count)];
        figures(&made(&Person { counters, ..who.clone() }, motes))
    };
    let (none, few) = (told(0.0), told(FEW));
    let grows = |(n, (none, few)): (usize, (&f64, &f64))| (*few - *none > 1.0e-6).then_some((n, *none, *few));
    none.iter().zip(&few).enumerate().find_map(grows)
}

/// Every champion with a count, and the name of it.
fn counted() -> Vec<(String, String)> {
    let (champions, kits) = read_kits();
    let count = |champion: &gamedata::Champion| {
        let kit = kits.get(&gamedata::kit_key(&champion.id))?;
        let name = kit.mechanics.iter().find_map(|mechanic| match mechanic {
            Mechanic::Counter { name, .. } => Some(name.clone()),
            _ => None,
        })?;
        Some((champion.id.clone(), name))
    };
    champions.iter().filter_map(count).collect()
}

#[test]
fn the_damage_and_the_thresholds_change_at_the_same_stack() {
    let all = counted();
    assert!(["Smolder", "Veigar", "Nasus", "AurelionSol"].iter().all(|wanted| all.iter().any(|(id, _)| id == wanted)));
    each(&all, |(champion, name)| {
        let base = Person { ranks: Some([5, 1, 3, 2]), ..person(champion, 11) };
        for motes in MOTES {
            let Some((place, none, few)) = scale(&base, name, motes) else { continue };
            // Every tenth of a minute, so that each threshold is come to from both sides.
            for tenth in 20..360 {
                let who = Person { minute: f64::from(tenth) / 10.0, ..base.clone() };
                let farmed = made(&who, motes);
                let shown = (FEW * (figures(&farmed)[place] - none) / (few - none)).round();
                let counters = vec![(name.clone(), shown)];
                let told = made(&Person { counters, ..who.clone() }, motes);
                close(figures(&told)[place], figures(&farmed)[place]);
                let seen = |made: &Fighter| format!("{:?}{:?}", made.abilities, made.effects);
                assert!(
                    seen(&farmed) == seen(&told),
                    "{champion} at {} min with {motes} motes: the damage has {shown}, something else another count",
                    who.minute
                );
            }
        }
    });
}
