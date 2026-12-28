//! The keys that heal by the damage behind them, as the sheets of the game say them.

use combat::{
    Ability, Aim, BoostStat, Counted, Effect, Event, Fighter, Heals, Packet, PacketEffect, Rule,
    Stat,
};

use crate::common::{at_11, close, fighter, read_gear, read_kits, triggered};
use fighters::{prepare, Person, Sheets};
use gamedata::kit::{HitKind, Slot};

fn of(champion: &str) -> Fighter {
    fighter(&at_11(champion), &[])
}

fn rules(fighter: &Fighter) -> Vec<&Heals> {
    let found = fighter.effects.iter().filter_map(|effect| match effect {
        Effect::Rule(Rule::Heals(heals)) => Some(heals),
        _ => None,
    });
    found.collect()
}

fn heal(ability: &Ability) -> &Packet {
    let found = ability
        .packets
        .iter()
        .find(|packet| packet.effect == PacketEffect::Heal);
    match found {
        Some(packet) => packet,
        None => panic!("{ability:?}"),
    }
}

/// The coefficient of the term of a heal that reads `stat`.
fn coef(packet: &Packet, stat: Stat) -> f64 {
    let terms = packet.amount.terms.iter().filter(|term| term.stat == stat);
    terms.map(|term| term.coef).sum()
}

#[test]
fn keys_that_act_as_attacks_steal_life_by_their_share() {
    for (champion, key, share) in [
        ("Ezreal", 0, 1.0),
        ("Samira", 0, 1.0),
        ("XinZhao", 1, 0.33),
        ("Annie", 0, 0.0),
    ] {
        close(of(champion).abilities[key].life_steal, share);
    }
}

#[test]
fn healing_of_the_abilities_alone_is_not_omnivamp() {
    for champion in ["Ambessa", "Morgana"] {
        let fighter = of(champion);
        let drains = rules(&fighter)
            .iter()
            .any(|rule| matches!(rule, Heals::Abilities { share } if *share > 0.0));
        assert!(drains, "{champion}: {:?}", rules(&fighter));
        assert_eq!(fighter.stats.omnivamp, 0.0, "{champion}");
    }
}

#[test]
fn a_heal_of_a_passive_lasts_with_its_burn() {
    let lillia = of("Lillia");
    let [Heals::Burning {
        applied,
        seconds,
        each,
        further,
    }] = rules(&lillia)[..]
    else {
        panic!("{:?}", rules(&lillia))
    };
    assert!(applied.abilities != 0 && !applied.attacks);
    close(*seconds, 3.0);
    close(*further, 0.15);
    assert!(each.flat + each.per_level > 0.0 || !each.terms.is_empty());
}

#[test]
fn stacks_that_drain_keep_their_share() {
    let briar = of("Briar");
    assert_eq!(rules(&briar), [&Heals::Stacks { share: 0.25 }]);
}

#[test]
fn a_blow_in_place_of_an_attack_heals_by_the_attack_too() {
    let briar = of("Briar");
    let bite = heal(&briar.abilities[1]);
    let (dealt, plain) = (coef(bite, Stat::DamageDealt), coef(bite, Stat::AttackDamage));
    assert!(dealt > 0.2 && plain > 0.0 && plain < dealt, "{bite:?}");
}

/// Camille gets back what got past the armor; Trundle what his text asks of the target's health.
#[test]
fn only_a_heal_off_the_damage_dealt_loses_what_resistances_take() {
    for (champion, key, share) in [("Camille", 1, 100.0 / 180.0), ("Trundle", 3, 1.0)] {
        let ability = &of(champion).abilities[key];
        let asked = ability.packets.iter().find_map(|packet| match packet.effect {
            PacketEffect::Damage(_) => packet.amount.terms.iter().find(|term| term.target),
            _ => None,
        });
        let got = heal(ability).amount.terms.iter().find(|term| term.target);
        let (Some(asked), Some(got)) = (asked, got) else {
            panic!("{ability:?}")
        };
        close(got.coef, share * asked.coef);
    }
}

#[test]
fn damage_stored_by_a_key_comes_back() {
    for (champion, share) in [("DrMundo", None), ("Rengar", Some(0.5)), ("Locke", Some(1.0))] {
        let fighter = of(champion);
        let Some(kept) = fighter.abilities[1].gives_back else {
            panic!("{champion}: {:?}", fighter.abilities[1])
        };
        assert!(kept.seconds > 1.0 && kept.share > 0.0, "{champion}: {kept:?}");
        if let Some(share) = share {
            close(kept.share, share);
        }
        // Half of it is lost when the blow that ends it finds nobody, and only Mundo has that.
        close(kept.back, if champion == "DrMundo" { 0.9 } else { 1.0 });
        assert_eq!(kept.most > 0.0, champion == "Locke", "{champion}: {kept:?}");
    }
}

#[test]
fn ground_that_cuts_healing_cuts_it() {
    let varus = of("Varus");
    let cuts = varus.abilities[2].packets.iter().any(|packet| {
        packet.aim == Aim::Enemy
            && matches!(packet.effect, PacketEffect::Boost { stat: BoostStat::HealingReceived, .. })
    });
    assert!(cuts, "{:?}", varus.abilities[2].packets);
}

#[test]
fn darius_q_heals_once_for_each_enemy_hit() {
    let darius = of("Darius");
    let q = &darius.abilities[0];
    assert_eq!(q.packets.iter().filter(|packet| packet.effect == PacketEffect::Heal).count(), 0);
    let heals: Vec<_> = darius
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Triggered { on, does, .. }
                if *on == Event::Counted(Counted::ability(0))
                    && does.packets.iter().any(|packet| packet.effect == PacketEffect::Heal) =>
            {
                Some(does)
            }
            _ => None,
        })
        .collect();
    assert_eq!(heals.len(), 1, "{:?}", darius.effects);
    let [heal] = heals[0]
        .packets
        .iter()
        .filter(|packet| packet.effect == PacketEffect::Heal)
        .collect::<Vec<_>>()[..]
    else {
        panic!("{:?}", heals[0])
    };
    close(coef(heal, Stat::MissingHealth), 0.17);
}

/// The blade of the Q heals once for each champion it hits: none of what heals by damage adds to it.
#[test]
fn the_q_of_darius_heals_only_once() {
    let darius = of("Darius");
    assert!(rules(&darius).is_empty(), "{:?}", rules(&darius));
    close(darius.abilities[0].life_steal, 0.0);
    let heals = |of: &Ability| of.packets.iter().filter(|p| p.effect == PacketEffect::Heal).count();
    let set_off: usize = triggered(&darius).map(|(_, _, does)| heals(does)).sum();
    assert_eq!((heals(&darius.abilities[0]), set_off), (0, 1));
}

#[test]
fn a_key_paid_with_health_charges_it_once() {
    let paying: [(&str, &[usize]); 4] = [
        ("Vladimir", &[1, 2]),
        ("DrMundo", &[0, 1, 2]),
        ("Soraka", &[1]),
        ("Zac", &[0, 1, 2]),
    ];
    for (champion, keys) in paying {
        // In company: a key for an ally is not pressed by one who has none.
        let fighter = fighter(&Person { alone: false, ..at_11(champion) }, &[]);
        for &key in keys {
            let prices = fighter.abilities[key].packets.iter().filter(|packet| {
                packet.aim == Aim::Caster && matches!(packet.effect, PacketEffect::Damage(_))
            });
            assert_eq!(prices.count(), 1, "{champion} {key}");
        }
    }
}

#[test]
fn a_shield_that_takes_its_time_is_no_heal_of_the_burn() {
    let (champions, mut kits) = read_kits();
    let lillia = kits.get_mut("lillia").expect("Lillia's kit");
    let passive = lillia.abilities.iter_mut().filter(|ability| ability.slot == Slot::P);
    let heals = passive.flat_map(|ability| &mut ability.hits).filter(|hit| hit.kind == HitKind::Heal);
    heals.for_each(|hit| hit.kind = HitKind::Shield);
    let sheets = Sheets::new(&champions, kits, read_gear());
    let made = prepare(&sheets, &at_11("Lillia")).expect("Lillia's sheet").with(&[]);
    assert!(rules(&made).is_empty(), "{:?}", rules(&made));
}
