//! Permanent principles of what has nothing to act on: a cut of healing against who is never healed,
//! armor penetration against no armor, a resistance against who never deals its kind of damage. Every
//! real item with the attribute is tried in three kinds of hands, against the same fighter with that
//! attribute alone taken out: whatever else the item does, the two fights are the same to the last digit.

mod common;

use combat::{simulate, Bonus, BoostStat, Effect, Fighter, PacketEffect, Resist, Scene, Stats};
use common::{each, settled};
use fighters::{prepare, Person, Prepared};

/// A shooter, a bruiser and a mage, none of whom hits harder for being tougher.
const OWNERS: [&str; 3] = ["Caitlyn", "Darius", "Ahri"];

/// How to take an attribute out of a fighter, wherever one keeps it.
struct Attribute {
    /// Down to what the champion has of it without items.
    stats: fn(&mut Stats, &Stats),
    stacks: fn(&mut Bonus),
    rule: fn(&mut Effect),
    given: fn(&PacketEffect) -> bool,
}

const NOTHING: Attribute = Attribute { stats: |_, _| {}, stacks: |_| {}, rule: |_| {}, given: |_| false };

impl Attribute {
    fn out_of(&self, with: &Fighter, bare: &Fighter) -> Fighter {
        let mut one = with.clone();
        (self.stats)(&mut one.stats, &bare.stats);
        let mut packets: Vec<_> = one.abilities.iter_mut().map(|ability| &mut ability.packets).collect();
        for effect in &mut one.effects {
            (self.rule)(effect);
            match effect {
                Effect::Stacking { each, .. } => (self.stacks)(each),
                Effect::Stacks(stacks) => [&mut stacks.each, &mut stacks.at_max].into_iter().for_each(self.stacks),
                Effect::Triggered { does, .. } => packets.push(&mut does.packets),
                _ => {}
            }
        }
        packets.into_iter().for_each(|all| all.retain(|packet| !(self.given)(&packet.effect)));
        one
    }
}

fn ready(champion: &str, alone: bool) -> Prepared<'static> {
    let who = Person { champion: champion.into(), level: 13, minute: 22.0, alone, ..Default::default() };
    prepare(&settled().0, &who).expect("the champion has a sheet")
}

/// Every item that gives the attribute to one of the owners: with all it does, and with all but that.
fn hands(alone: bool, attribute: &Attribute) -> Vec<(String, [Fighter; 2])> {
    let mut hands = Vec::new();
    for owner in OWNERS {
        let owned = ready(owner, alone);
        let bare = owned.with(&[]);
        for (id, name) in &settled().1 {
            let with = owned.with(&[(*id, 0.0)]);
            let without = attribute.out_of(&with, &bare);
            if without != with {
                hands.push((format!("{name} of {owner}"), [with, without]));
            }
        }
    }
    assert!(!hands.is_empty(), "no item gives it");
    hands
}

/// Nothing against the `idle`, one against one and two against two, and something against `busy`.
fn principle(attribute: &Attribute, idle: [&str; 2], quiet: fn(&mut Stats), busy: &str) {
    for alone in [true, false] {
        let people = if alone { 1 } else { 2 };
        let mut idle = idle.map(|foe| ready(foe, alone).with(&[]));
        idle.iter_mut().for_each(|foe| quiet(&mut foe.stats));
        let (friend, busy) = (ready("Jinx", alone).with(&[]), ready(busy, alone).with(&[]));
        each(&hands(alone, attribute), |(who, both)| {
            let fought = |foes: &[Fighter]| {
                let team = |one: &Fighter| [one.clone(), friend.clone()];
                both.each_ref().map(|one| simulate(Scene::TeamFight, &team(one)[..people], foes).expect("both stand"))
            };
            for foes in idle.chunks(people) {
                let [with, without] = fought(foes);
                assert_eq!(with, without, "{who}, {people} against {people}");
            }
            if alone {
                let [with, without] = fought(std::slice::from_ref(&busy)).map(|fight| fight.margin);
                assert!(with > without, "{who}: {with} with it, {without} without");
            }
        });
    }
}

#[test]
fn a_cut_of_healing_is_nothing_against_who_is_never_healed() {
    let cut = Attribute {
        rule: |effect| {
            if let Effect::AntiHeal { seconds } | Effect::Reflect { anti_heal_seconds: seconds, .. } = effect {
                *seconds = 0.0;
            }
        },
        given: |effect| matches!(effect, PacketEffect::Wound { .. }),
        ..NOTHING
    };
    // Everybody gets a little health back with time, and a cut takes from that too.
    principle(&cut, ["Ashe", "Malphite"], |foe| foe.health_per_5 = 0.0, "Aatrox");
}

#[test]
fn armor_penetration_is_nothing_against_no_armor() {
    let penetration = Attribute {
        stats: |has, bare| (has.armor_pen, has.lethality) = (bare.armor_pen, bare.lethality),
        stacks: |bonus| (bonus.armor_pen, bonus.lethality) = (0.0, 0.0),
        rule: |effect| {
            if let Effect::Shred { armor, .. } = effect {
                *armor = 0.0;
            }
        },
        given: |effect| {
            use PacketEffect::{Boost, Reduction};
            matches!(effect, Boost { stat: BoostStat::ArmorPen | BoostStat::Lethality, .. })
                || matches!(effect, Reduction { stat: Resist::Armor, .. })
        },
    };
    principle(&penetration, ["Ashe", "Lux"], |foe| (foe.armor, foe.base_armor) = (0.0, 0.0), "Malphite");
}

#[test]
fn magic_resistance_is_nothing_against_who_deals_no_magic_damage() {
    let resistance = Attribute {
        stats: |has, bare| has.magic_resist = bare.magic_resist,
        stacks: |bonus| bonus.magic_resist = 0.0,
        given: |effect| matches!(effect, PacketEffect::Boost { stat: BoostStat::MagicResist, .. }),
        ..NOTHING
    };
    principle(&resistance, ["Garen", "Draven"], |_| {}, "Annie");
}

#[test]
fn armor_is_nothing_against_who_deals_no_physical_damage() {
    let armor = Attribute {
        stats: |has, bare| has.armor = bare.armor,
        stacks: |bonus| bonus.armor = 0.0,
        given: |effect| matches!(effect, PacketEffect::Boost { stat: BoostStat::Armor, .. }),
        ..NOTHING
    };
    // A mage deals nothing but magic damage only while it does not attack.
    principle(&armor, ["Annie", "Karthus"], |foe| foe.attack_speed = 0.0, "Draven");
}
