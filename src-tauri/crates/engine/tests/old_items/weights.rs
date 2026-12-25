//! Stat weights: the table the item scores are built on.

use engine::old_items::{weight, weights};
use engine::ItemStyle;

#[test]
fn every_weight_is_positive_a_stat_that_does_not_matter_is_left_out() {
    for style in ItemStyle::ALL {
        assert!(!weights(style).is_empty(), "{style:?}");
        for (stat, w) in weights(style) {
            assert!(*w > 0.0, "{style:?} {stat}");
        }
    }
}

#[test]
fn only_the_styles_that_build_crit_weigh_it_enough_to_count() {
    let crit: Vec<ItemStyle> = ItemStyle::ALL.into_iter().filter(|&s| weight(s, "crit") >= 0.5).collect();
    assert_eq!(crit, [ItemStyle::Marksman, ItemStyle::CritFighter]);
}
