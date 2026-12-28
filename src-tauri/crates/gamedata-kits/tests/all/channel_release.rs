use gamedata::kit::{Mechanic, Slot, Timing};

use super::common::{ability, hit, kit};

#[test]
fn nunu_ultimate_blows_once_when_its_channel_is_over() {
    let nunu = kit("nunu");
    let ultimate = ability(&nunu, Slot::R);
    let channel = ultimate.channel.expect("Nunu channels R");
    assert!(channel.at_end && channel.breaks && channel.after == Some(3.0), "{channel:?}");
    // One blow of its own, not a stream of shots nor a burn over the channel.
    assert_eq!(hit(ultimate, "MaximumDamage").timing, Timing::Instant);
    assert!(!nunu.mechanics.iter().any(|mechanic| matches!(mechanic, Mechanic::RapidFire { .. })));
}
