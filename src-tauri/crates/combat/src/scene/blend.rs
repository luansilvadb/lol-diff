//! Turns what was measured into the two times of a scene.

use super::Scene;
use crate::sim::measure::Measure;

/// Seconds that losing a whole health bar in a trade is worth.
const BAR_SECONDS: f64 = 10.0;
/// Weight of the short trade in a lane.
const TRADE_WEIGHT: f64 = 0.5;

/// Up to here a margin is exact; beyond it, it grows ever slower towards twice this, so that a
/// lopsided scene does not drown the others when they are added up.
const EXACT_MARGIN: f64 = 12.0;

/// `(time_to_kill, time_to_die)`. The shorter of the two is as measured; the longer one is drawn
/// in so that their difference is the compressed margin.
pub(crate) fn read(scene: Scene, measure: &Measure) -> (f64, f64) {
    let (kill, die) = measured(scene, measure);
    // One curve over the whole margin keeps the order of any two purchases, long fights included.
    let size = (die - kill).abs();
    let kept = if size <= EXACT_MARGIN {
        size
    } else {
        EXACT_MARGIN + EXACT_MARGIN * ((size - EXACT_MARGIN) / size)
    };
    if die >= kill {
        (kill, kill + kept)
    } else {
        (die + kept, die)
    }
}

fn measured(scene: Scene, measure: &Measure) -> (f64, f64) {
    let [mine, theirs] = measure.surplus.map(|left| measure.fought + left);
    match scene {
        Scene::Lane => {
            let [my_loss, their_loss] = measure.trade();
            let mix = |fight: f64, loss: f64| {
                fight * (1.0 - TRADE_WEIGHT) + BAR_SECONDS * (1.0 - loss) * TRADE_WEIGHT
            };
            (mix(theirs, their_loss), mix(mine, my_loss))
        }
        Scene::Encounter | Scene::TeamFight => (theirs, mine),
    }
}
