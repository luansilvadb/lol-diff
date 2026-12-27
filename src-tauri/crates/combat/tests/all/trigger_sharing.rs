use combat::{simulate_explained, Effect, Event, Scene, Source};

use super::common::body;
use super::common::dummy::{self, dummy, instant_bolt};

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
