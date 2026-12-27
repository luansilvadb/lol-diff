//! Champion stats by level.

use engine::live::stat_at;

#[test]
fn a_stat_grows_with_the_level() {
    assert_eq!(stat_at(40.0, 5.0, 1.0), 40.0);
    assert!((stat_at(40.0, 5.0, 18.0) - 125.0).abs() < 0.01);
}
