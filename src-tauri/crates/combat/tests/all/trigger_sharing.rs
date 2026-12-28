use combat::{simulate_explained, Condition, Effect, Event, Fighter, Scene, Shape, Source};

use super::common::body;
use super::common::dummy::{self, dummy, instant_bolt, near, turret};

/// How far the turret and the dummy stand from each other, so that a condition at this distance
/// holds in part.
const MIDDLE: f64 = 1000.0;
/// A range nobody is out of.
const EVERYWHERE: f64 = 5000.0;

fn shared_event_parts(reverse: bool) -> (f64, f64) {
    let events = if reverse {
        [(Event::Every, 100.0), (Event::Start, 100.0)]
    } else {
        [(Event::Start, 100.0), (Event::Every, 100.0)]
    };
    let mut mine = body(5000.0);
    for (on, damage) in events {
        let mut does = instant_bolt(damage, 6.0);
        does.waits_with = Some(7);
        mine.effects.push(Effect::Triggered {
            on,
            when: Vec::new(),
            does: Box::new(does),
        });
    }
    let (_, parts) = simulate_explained(Scene::TeamFight, &[mine], &[dummy()]).unwrap();
    let damage = |effect| {
        parts
            .iter()
            .find(|part| part.source == Source::Effect(effect))
            .map_or(0.0, |part| part.damage)
    };
    if reverse {
        (damage(1), damage(0))
    } else {
        (damage(0), damage(1))
    }
}

#[test]
fn shared_cooldown_is_split_without_list_order_mattering() {
    let first = shared_event_parts(false);
    let reversed = shared_event_parts(true);
    assert!(
        first.0 > 0.0 && first.0 < 100.0,
        "start event damage: {:.3}",
        first.0
    );
    assert!(
        (reversed.0 - first.0).abs() < 0.01,
        "{first:?} vs {reversed:?}"
    );
    assert!(
        (reversed.1 - first.1).abs() < 0.01,
        "{first:?} vs {reversed:?}"
    );
}

#[test]
fn shared_cooldown_never_spends_more_than_one_recharge_budget() {
    let (start, every) = shared_event_parts(false);
    let uses = (start + every) / 100.0;
    let allowed = 1.0 + dummy::FIGHT / 6.0;
    assert!(
        uses <= allowed + 0.01,
        "{uses:.3} uses, at most {allowed:.3}"
    );
}

/// Damage of each piece of 100 that `on` sets off, on the same recharge when there are several.
fn damage_by_piece(
    (mine, target): (Fighter, Fighter),
    (on, cooldown, mana): (Event, f64, f64),
    pieces: &[Option<Condition>],
) -> Vec<f64> {
    let mut mine = mine;
    let first = mine.effects.len();
    for when in pieces {
        let mut does = instant_bolt(100.0, cooldown);
        // In reach from the start: how far the target is must be up to the conditions alone.
        does.range = EVERYWHERE;
        does.mana_cost = mana;
        does.waits_with = (pieces.len() > 1).then_some(7);
        mine.effects.push(Effect::Triggered {
            on,
            when: when.iter().copied().collect(),
            does: Box::new(does),
        });
    }
    let (_, parts) = simulate_explained(Scene::TeamFight, &[mine], &[target]).unwrap();
    let dealt = |effect| {
        let part = parts
            .iter()
            .find(|part| part.source == Source::Effect(effect));
        part.map_or(0.0, |part| part.damage)
    };
    (first..first + pieces.len()).map(dealt).collect()
}

/// A piece that works below `limit` and one that works beyond it, as a rune with a near and a far
/// kind of damage, against what one piece with that recharge to itself does.
fn near_and_far(limit: f64) -> (f64, f64, f64) {
    let found = |pieces: &[Option<Condition>]| {
        damage_by_piece((turret(), dummy()), (Event::Every, 6.0, 0.0), pieces)
    };
    let near = Some(Condition::CloserThan(limit));
    let far = Some(Condition::FartherThan(limit));
    let pair = found(&[near, far]);
    let turned = found(&[far, near]);
    assert!(
        (pair[0] - turned[1]).abs() < 0.01 && (pair[1] - turned[0]).abs() < 0.01,
        "list order matters: {pair:?} vs {turned:?}"
    );
    (pair[0], pair[1], found(&[None])[0])
}

#[track_caller]
fn all_of_it((near, far, alone): (f64, f64, f64)) {
    assert!(alone > 100.0, "alone: {alone:.3}");
    assert!(
        (near + far - alone).abs() < 0.01 * alone,
        "near {near:.3} + far {far:.3}, one piece by itself {alone:.3}"
    );
}

#[test]
fn opposite_pieces_give_a_near_target_all_of_the_recharge() {
    let found = near_and_far(100_000.0);
    assert!(found.1 == 0.0, "far piece: {:.3}", found.1);
    all_of_it(found);
}

#[test]
fn opposite_pieces_give_a_far_target_all_of_the_recharge() {
    let found = near_and_far(0.0);
    assert!(found.0 == 0.0, "near piece: {:.3}", found.0);
    all_of_it(found);
}

#[test]
fn opposite_pieces_split_a_target_between_them_without_losing_any() {
    let found = near_and_far(MIDDLE);
    assert!(found.0 > 0.0 && found.1 > 0.0, "{found:?}");
    all_of_it(found);
}

#[test]
fn mana_for_one_use_of_pieces_that_share_gives_one_use() {
    let mut mine = turret();
    (mine.stats.mana, mine.current_mana) = (100.0, Some(100.0));
    let found = |pieces: &[Option<Condition>]| {
        let fighters = (mine.clone(), dummy());
        damage_by_piece(fighters, (Event::Every, 6.0, 100.0), pieces)
    };
    let (pair, alone) = (found(&[None, None]), found(&[None])[0]);
    near(alone, 100.0, 0.1);
    // Held back twice over, the rest would only trickle out, and never all of it.
    near(pair[0] + pair[1], alone, 0.01);
}

#[test]
fn a_recharge_waits_for_a_target_its_piece_works_on() {
    // Above half its health for the first seconds, under the turret's fire.
    let below_half = [Some(Condition::TargetBelow(0.5))];
    let fighters = (turret(), body(1000.0));
    let found = damage_by_piece(fighters, (Event::Every, 30.0, 0.0), &below_half)[0];
    // What was at hand of so long a recharge: more than half a use, and never more than one.
    assert!(found > 50.0 && found < 100.1, "{found:.3}");
}

#[test]
fn a_piece_over_an_area_spends_a_whole_use_on_the_one_it_works_on() {
    let dealt_by = |enemies: &[Fighter]| {
        let mut does = instant_bolt(100.0, 6.0);
        (does.range, does.shape) = (EVERYWHERE, Shape::Everyone);
        let when = vec![Condition::TargetBelow(0.5)];
        let mut mine = body(5000.0);
        mine.effects.push(Effect::Triggered { on: Event::Every, when, does: Box::new(does) });
        let (_, parts) = simulate_explained(Scene::TeamFight, &[mine], enemies).unwrap();
        parts.iter().filter(|part| part.source == Source::Effect(0)).map(|part| part.damage).sum::<f64>()
    };
    let hurt = Fighter { current_health: Some(1.0e5), ..dummy() };
    // The same two, one of them healthy: it gets nothing, and the recharge comes back no quicker.
    near(dealt_by(&[hurt.clone(), dummy()]), 0.5 * dealt_by(&[hurt.clone(), hurt]), 1.0);
}
