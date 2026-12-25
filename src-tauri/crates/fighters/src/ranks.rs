//! The order an ordinary player levels the abilities in, worked out from the sheet. The one place
//! to change once the real orders are known.

use combat::{simulate, Ability, Fighter, Scene, Stats};
use gamedata::gear::GearStat;
use gamedata::kit::{Kit, Slot};
use gamedata::Champion;

use crate::context::{ordinary, Who};
use crate::kit::packet;
use crate::prepared::Prepared;
use crate::{profile, Sheets};

const BASIC: [Slot; 3] = [Slot::Q, Slot::W, Slot::E];
/// Levels at which an ultimate gains a rank.
const ULTIMATE: [u8; 3] = [6, 11, 16];
/// Ability points a champion ever gets.
const POINTS: u8 = 18;
/// Where the order is judged, whatever the level asked about: the same player never changes it.
const JUDGED_AT: u8 = 11;

/// What players put on Q beyond what a duel shows: it is nearly always the key that clears waves
/// and is used from afar. With it the first key agrees with common practice for two in three
/// champions; past this figure Q always wins.
const HABIT: f64 = 0.3;

/// Ranks of the passive (always 1), Q, W, E and R at `who.level`.
pub(crate) fn usual(sheets: &Sheets, champion: &Champion, kit: &Kit, who: &Who) -> [u8; 5] {
    let most = |slot: Slot| kit.abilities.iter().filter(|a| a.slot == slot).map(|a| a.ranks).max().unwrap_or(0);
    let ultimate = most(Slot::R);
    let mut keys = BASIC.to_vec();
    if ultimate > 4 {
        // It is levelled like any other key.
        keys.push(Slot::R);
    }
    let worth = |slot: Slot, rank: u8| {
        let mut ranks = [1; 5];
        ranks[slot as usize] = rank;
        margin(sheets, champion, kit, Who { ranks, level: JUDGED_AT, ..who.clone() })
    };
    let first = worth(Slot::P, 1);
    let habit = |slot| if slot == Slot::Q { HABIT } else { 0.0 };
    let gain = |slot| worth(slot, most(slot).max(1)) - first + habit(slot);
    let mut order: Vec<(Slot, f64)> = keys.iter().map(|&slot| (slot, gain(slot))).collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut ranks = [1, 0, 0, 0, 0];
    // An ultimate with one rank, or one more than usual, is there from the first level.
    ranks[Slot::R as usize] = u8::from(ultimate == 1 || ultimate == 4);
    for level in 1..=who.level.min(POINTS) {
        if (ultimate == 3 || ultimate == 4) && ULTIMATE.contains(&level) {
            ranks[Slot::R as usize] += 1;
            continue;
        }
        let learned = |slot: Slot| ranks[slot as usize];
        let mut open =
            order.iter().map(|(slot, _)| *slot).filter(|&slot| learned(slot) < most(slot) && 2 * learned(slot) < level);
        // One point in each key first, then the best one that can still take one.
        let untouched = open.clone().find(|&slot| level <= 3 && learned(slot) == 0);
        if let Some(slot) = untouched.or_else(|| open.next()) {
            ranks[slot as usize] += 1;
        }
    }
    ranks
}

/// How a fight against an ordinary enemy goes with these ranks: seconds ahead.
fn margin(sheets: &Sheets, champion: &Champion, kit: &Kit, mut who: Who) -> f64 {
    who.casts = profile::casts(&who, kit);
    let mut prepared = Prepared::bare(sheets, champion, kit, who);
    // Halfway through a match, with items that go its way.
    let damage =
        if prepared.who.adaptive_physical { (GearStat::AttackDamage, 70.0) } else { (GearStat::AbilityPower, 130.0) };
    for (stat, amount) in [damage, (GearStat::Health, 500.0), (GearStat::AbilityHaste, 20.0)] {
        prepared.bag.add(stat, amount);
    }
    let fighter = prepared.with(&[]);
    let enemy = enemy();
    let of = |scene| {
        let outcome = simulate(scene, std::slice::from_ref(&fighter), std::slice::from_ref(&enemy));
        // Relative to what each side takes, so that neither a fast nor a slow fight weighs more.
        outcome.map_or(0.0, |outcome| (outcome.time_to_die.max(0.1) / outcome.time_to_kill.max(0.1)).ln())
    };
    of(Scene::Lane) + of(Scene::Encounter)
}

/// Someone who hits back with a bit of everything.
fn enemy() -> Fighter {
    let blow = |kind| packet(combat::PacketEffect::Damage(kind), combat::Formula::flat(150.0), combat::Aim::Enemy);
    let packets = vec![blow(combat::DamageType::Physical), blow(combat::DamageType::Magic)];
    let blow = Ability { cooldown: 6.0, cast_time: 0.25, range: 600.0, packets, ..Default::default() };
    let stats = Stats { attack_range: 400.0, crit_damage: 2.0, ..ordinary() };
    Fighter {
        stats,
        level: JUDGED_AT,
        current_health: None,
        current_mana: None,
        abilities: vec![blow],
        effects: Vec::new(),
    }
}
