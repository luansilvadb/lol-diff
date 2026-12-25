//! Which of the three scenes a real fight was.

use advisor::{Lane, Scene};

/// In matches told kill by kill, those who share a lane meet there at an even pace until about
/// this minute; the few times they do later are encounters like any other.
const LANES_LAST: f64 = 15.0;

/// A lane fight is between those who share the lane, while there are lanes. Somebody found alone
/// is an encounter, however many came.
pub(crate) fn kind(sizes: [usize; 2], lanes: &[Lane], minute: f64) -> Scene {
    let [one, other] = sizes;
    if one.min(other) > 1 && one.max(other) > 2 {
        return Scene::Teamfight;
    }
    let bottom = |lane: Lane| match lane {
        Lane::Support => Lane::Bottom,
        other => other,
    };
    let mut all = lanes.iter().copied().map(bottom);
    let first = all.next().unwrap_or(Lane::Jungle);
    let shared = first != Lane::Jungle && all.all(|lane| lane == first);
    if shared && minute <= LANES_LAST {
        Scene::Lane
    } else {
        Scene::Encounter
    }
}
