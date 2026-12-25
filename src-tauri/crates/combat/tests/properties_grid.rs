//! The long steps of the fight must not decide which of two purchases is better.

mod common;

use common::criteria::{grid_error, matches, quantile, SITUATIONS};

#[test]
fn the_gain_of_a_purchase_holds_against_much_finer_steps() {
    for (scene, size) in SITUATIONS {
        let (errors, wrong) = grid_error(scene, &matches(33, size, 100), 0.1);
        let p90 = quantile(&errors, 0.9);
        assert!(
            p90 <= 0.2 && wrong <= 0.015,
            "{scene:?} {size}: p90 {p90:.3} s, wrong sign {wrong:.3}"
        );
    }
}
