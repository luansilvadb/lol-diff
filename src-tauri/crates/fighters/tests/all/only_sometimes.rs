//! What a key only does against a wall, on its best spot, from afar or after another key: worth a
//! part of itself, never nothing and never all of it, and the ordinary blow the rest of the times.

use combat::{Ability, Aim, BoostStat, Condition, ControlKind as Held, PacketEffect, StateKind};
use crate::common::{
    at_11, cast, close, fighter, flat, key, on, plain, pressed, read_gear, read_kits, sheets, target, triggered,
};
use fighters::{prepare, Person, Sheets};
use gamedata::kit::Slot::{E, Q, R, W};
use gamedata::kit::{Circumstance, ControlKind, Depends, Hit, Slot, When, SHRED};

const WALL: f64 = 0.3;
const CHOSEN: f64 = 0.5;
const SPOT: f64 = 0.4;
const WAY: f64 = 0.4;
const COMBO: f64 = 0.6;
const ANOTHER: f64 = 0.3;
/// Seconds of a drag the game does not time.
const DISPLACED: f64 = 0.5;

fn hit<'a>(champion: &str, slot: Slot, source: &str, when: When) -> &'a Hit {
    let found = key(champion, slot).hits.iter().find(|hit| hit.source.ends_with(source) && hit.when == when);
    found.unwrap_or_else(|| panic!("{champion} {slot:?} has no {source}"))
}

/// Seconds of a control in the sheet at that rank.
fn seconds(champion: &str, slot: Slot, kind: ControlKind, rank: u8) -> f64 {
    let found = key(champion, slot).controls.iter().find(|control| control.kind == kind);
    found.expect("the control").duration.value(rank, 11, &|_| 0.0)
}

fn held(ability: &Ability, kind: Held) -> f64 {
    ability.controls.iter().filter(|control| control.kind == kind).map(|control| control.seconds).sum()
}

#[test]
fn a_wall_is_there_for_some_of_the_fights() {
    let (_, vayne) = pressed(&at_11("Vayne"), E);
    close(held(&vayne, Held::Stun), WALL * 1.5);
    let more = plain(hit("Vayne", E, "EmpoweredDamageTT", When::IfCondition), 3);
    close(flat(&vayne), plain(hit("Vayne", E, "TotalDamage", When::Always), 3) + WALL * more);

    // The same blow twice, the second against the wall.
    let (_, poppy) = pressed(&at_11("Poppy"), E);
    close(flat(&poppy), (1.0 + WALL) * plain(hit("Poppy", E, "TackleDamage", When::Always), 3));
    close(held(&poppy, Held::Stun), WALL * seconds("Poppy", E, ControlKind::Stun, 3));
}

#[test]
fn whoever_brings_the_wall_finds_it_more_often() {
    for (champion, slot, rank, kind, of) in [
        ("Ornn", E, 3, ControlKind::KnockUp, Held::Airborne),
        ("Skarner", E, 3, ControlKind::Stun, Held::Stun),
        ("Gnar", R, 2, ControlKind::Stun, Held::Stun),
    ] {
        // Gnar only throws anybody while he is big, which is when there is a team to fight.
        let (_, made) = pressed(&Person { alone: false, ..at_11(champion) }, slot);
        close(held(&made, of), CHOSEN * seconds(champion, slot, kind, rank));
    }
}

#[test]
fn a_stun_that_is_only_sometimes_there_leaves_the_drag_the_rest_of_the_times() {
    // Only with somebody on each side of Sett: one alone is dragged in all the same, and not stunned.
    let (_, sett) = pressed(&at_11("Sett"), E);
    close(held(&sett, Held::Stun), ANOTHER * seconds("Sett", E, ControlKind::Stun, 3));
    close(held(&sett, Held::Airborne), (1.0 - ANOTHER) * DISPLACED);
}

#[test]
fn the_best_spot_takes_the_place_of_the_ordinary_one() {
    let (_, lillia) = pressed(&at_11("Lillia"), W);
    let mixed = |all: &Hit, best: &Hit, rank: u8| (1.0 - SPOT) * plain(all, rank) + SPOT * plain(best, rank);
    let (all, middle) =
        (hit("Lillia", W, "FlatDamage", When::Always), hit("Lillia", W, "FlatDamageSweetSpot", When::AtBest));
    close(flat(&lillia), mixed(all, middle, 1));
    // Two blows at the edge in the place of one: the ordinary one is lost once, not twice.
    let (whole, zaahen) = pressed(&at_11("Zaahen"), E);
    let (all, edge) =
        (hit("Zaahen", E, "BaseDamageCalc", When::Always), hit("Zaahen", E, "BonusDamageCalc", When::AtBest));
    close(flat(&zaahen), mixed(all, edge, 3));
    let share = hit("Zaahen", E, "PercentHPDamage*100", When::AtBest).formula.terms[0].coef[2];
    close(cast(&whole, &zaahen)[1], SPOT * share * target().health);
    // Whoever is not in the middle of the flare is slowed instead.
    let (_, leona) = pressed(&at_11("Leona"), R);
    close(held(&leona, Held::Stun), SPOT * 1.75);
    close(leona.slows.iter().map(|slow| slow.seconds).sum(), (1.0 - SPOT) * 1.75);
}

#[test]
fn what_grows_with_the_distance_goes_part_of_the_way() {
    let (_, nidalee) = pressed(&at_11("Nidalee"), Q);
    let near = plain(hit("Nidalee", Q, "HumanMinimumDamage", When::Always), 5);
    let far = plain(hit("Nidalee", Q, "HumanMaximumDamage", When::AtBest), 5);
    close(flat(&nidalee), near + WAY * (far - near));
    let (hecarim, charge) = pressed(&at_11("Hecarim"), E);
    let quicker = charge.packets.iter().filter_map(|packet| match packet.effect {
        PacketEffect::Boost { stat: BoostStat::MoveSpeed, .. } => Some(on(&hecarim, &packet.amount)),
        _ => None,
    });
    close(quicker.sum(), 0.25 + WAY * 0.4);
}

#[test]
fn a_ray_burns_true_on_whoever_was_studied_first() {
    let (velkoz, ray) = pressed(&at_11("Velkoz"), R);
    let [_, magic, pure] = cast(&velkoz, &ray);
    close(pure / (magic + pure), COMBO);
}

#[test]
fn a_condition_is_only_of_the_control_that_has_it() {
    // Every enemy she lands on is slowed for 2 s; who crosses the edge, 1.75 s more at that rank.
    let (_, aurora) = pressed(&at_11("Aurora"), R);
    let slows: Vec<f64> = aurora.slows.iter().map(|slow| slow.seconds).collect();
    assert_eq!(slows.len(), 2, "{slows:?}");
    close(slows[0], SPOT * 1.75);
    close(slows[1], 2.0);
    // The stun with fury takes the place of the other: one stun, between the two.
    let (_, renekton) = pressed(&at_11("Renekton"), W);
    let stuns: Vec<f64> = renekton.controls.iter().map(|control| control.seconds).collect();
    assert_eq!(stuns.len(), 1, "{stuns:?}");
    close(stuns[0], 0.75 + (1.5 - 0.75) / 3.0);
}

#[test]
fn whoever_has_to_step_into_its_own_area_does_not_always() {
    let (_, ekko) = pressed(&at_11("Ekko"), W);
    close(held(&ekko, Held::Stun), SPOT * 2.25);
}

#[test]
fn the_grass_hides_as_often_as_the_other_elements_are_there() {
    let (_, qiyana) = pressed(&at_11("Qiyana"), Q);
    let hidden = qiyana.packets.iter().filter_map(|packet| match packet.effect {
        PacketEffect::State { kind: StateKind::Invisible, seconds } => Some(seconds),
        _ => None,
    });
    close(hidden.sum(), 3.0 / 3.0);
}

/// Each thing a sheet says depends on something is in it, and reaches the fighter.
#[test]
fn nothing_depends_on_what_is_not_there() {
    let (champions, kits) = read_kits();
    let mut bare = kits.clone();
    bare.values_mut().flat_map(|kit| &mut kit.abilities).for_each(|ability| ability.depends.clear());
    let bare = Sheets::new(&champions, bare, read_gear());
    let mut seen = 0;
    for champion in &champions {
        let Some(kit) = kits.get(&gamedata::kit_key(&champion.id)) else { continue };
        for ability in &kit.abilities {
            for Depends { what, .. } in &ability.depends {
                seen += 1;
                let there = ability.hits.iter().any(|hit| hit.source == *what)
                    || ability.controls.iter().any(|control| format!("{:?}", control.kind) == *what)
                    || ability.boosts.iter().any(|boost| format!("{:?}", boost.stat) == *what)
                    || ability.states.iter().any(|state| format!("{:?}", state.kind) == *what)
                    || (what == SHRED && !ability.shreds.is_empty());
                assert!(there, "{} {:?}: {what}", champion.id, ability.slot);
            }
        }
        if kit.abilities.iter().any(|ability| !ability.depends.is_empty()) {
            assert_ne!(made(sheets(), &champion.id), made(&bare, &champion.id), "{}", champion.id);
        }
    }
    assert!(seen > 60, "{seen}");
}

fn made(sheets: &Sheets, champion: &str) -> String {
    let who = Person { alone: false, ..at_11(champion) };
    let made = prepare(sheets, &who).expect("the champion has a sheet").with(&[]);
    format!("{:?} {:?}", made.abilities, made.effects)
}

#[test]
fn a_part_that_needs_two_things_needs_both() {
    let rock = key("Qiyana", Q).depends.iter().filter(|needs| needs.what == "TremorDamage").map(|needs| needs.on);
    assert_eq!(rock.collect::<Vec<_>>(), [Circumstance::Among { have: 1, of: 3 }, Circumstance::Low]);
    let (_, qiyana) = pressed(&at_11("Qiyana"), Q);
    let slash = plain(hit("Qiyana", Q, "VanillaDamage", When::Always), 5);
    let more = plain(hit("Qiyana", Q, "TremorDamage", When::IfCondition), 5);
    close(flat(&qiyana), slash + more / 3.0 * 0.5);
}

#[test]
fn the_bonus_against_a_lone_enemy_lands_on_one_and_only_while_it_is_alone() {
    // "Increased to X if it hits only a single enemy": the line itself deals the ordinary blow only.
    let q = key("Mordekaiser", Q);
    let [ordinary] = q.hits.as_slice() else { panic!("{:?}", q.hits) };
    assert!(ordinary.source == "QDamage" && ordinary.when == When::Always);
    let made = fighter(&at_11("Mordekaiser"), &[]);
    let lone = triggered(&made).find(|(_, when, _)| matches!(when[..], [Condition::TargetAlone(_)]));
    let (.., does) = lone.expect("what a lone target takes on top");
    let [more] = does.packets.as_slice() else { panic!("{:?}", does.packets) };
    assert!(more.aim == Aim::Enemy && on(&made, &more.amount) > 0.0);
}
