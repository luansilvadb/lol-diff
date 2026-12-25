//! Turns what was measured into the two times of a scene.

use super::Scene;
use crate::sim::measure::Measure;

/// Seconds that losing a whole health bar in a trade is worth.
const BAR_SECONDS: f64 = 10.0;
/// Weight of the short trade in a lane.
const TRADE_WEIGHT: f64 = 0.5;

/// `(time_to_kill, time_to_die)`.
pub(crate) fn read(scene: Scene, measure: &Measure) -> (f64, f64) {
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
