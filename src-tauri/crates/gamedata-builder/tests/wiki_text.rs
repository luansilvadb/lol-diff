//! League wiki markup (Meraki's item effects) as plain text.

use gamedata_builder::text::wiki_to_plain;

#[test]
fn styling_links_and_tips_leave_their_visible_text() {
    assert_eq!(
        wiki_to_plain(
            "Basic attacks deal {{as|'''bonus''' physical damage}} [[on-hit]] against {{tip|minions}} and [[Champion ability|abilities]]."
        ),
        "Basic attacks deal bonus physical damage on-hit against minions and abilities."
    );
    assert_eq!(wiki_to_plain("Lasts {{fd|1.5}} seconds<br>within {{tt|cr 600}} units."), "Lasts 1.5 seconds within 600 units.");
}

#[test]
fn melee_and_ranged_values_and_level_ranges_are_written_out() {
    assert_eq!(
        wiki_to_plain("equal to {{as|{{rd|9%|6%}} of the target's '''current''' health}}"),
        "equal to 9% (melee) / 6% (ranged) of the target's current health"
    );
    assert_eq!(
        wiki_to_plain("{{rd|150 + (200-150)/10*(x-1) for 13|150*0.8 + (200*0.8-150*0.8)/10*(x-1) for 13|levels=1;9 to 20|pp=true}} damage"),
        "150–200 (melee) / 120–160 (ranged) damage"
    );
    assert_eq!(
        wiki_to_plain("increased by {{pp|0 to 75 by 5|0 to 100|key=%|color=health|type=target's '''missing''' health|key1=%}}"),
        "increased by 0–75% target's missing health"
    );
    assert_eq!(
        wiki_to_plain("a shield for {{rd|400 to 700 for 11|400*0.8 to 700*0.8 for 11}}"),
        "a shield for 400–700 (melee) / 320–560 (ranged)"
    );
}

#[test]
fn formulas_outside_templates_are_computed_and_broken_markup_does_not_hang() {
    assert_eq!(wiki_to_plain("up to 80 + (250-80)/17*(x-1) for 20, slowed by 25*0.5%"), "up to 80–250, slowed by 12.5%");
    assert_eq!(wiki_to_plain("{{as|open {{fd|2"), "as|open fd|2");
    assert_eq!(wiki_to_plain(""), "");
}

// The results JavaScript gives for the pattern with lookbehind and lookahead.
#[test]
fn a_sum_touching_a_word_is_computed_only_as_far_as_javascript_backs_off() {
    for (markup, expected) in [
        ("1*2*3a", "2*3a"),
        ("a1*2*3", "a1*6"),
        ("10*25x and 2*3.", "10*25x and 6"),
        ("v1.2*3", "v1.2*3"),
        ("150*0.8/2 units", "60 units"),
        ("1/0 of it", "Infinity of it"),
    ] {
        assert_eq!(wiki_to_plain(markup), expected, "{markup}");
    }
}

#[test]
fn spaces_radius_markers_and_options_follow_javascript() {
    assert_eq!(wiki_to_plain("a\u{A0}\u{A0}b \u{2003}c\u{FEFF}"), "a b c");
    assert_eq!(wiki_to_plain("er 5 cr 6 xcr 7"), "5 6 xcr 7");
    assert_eq!(wiki_to_plain("{{pp|key=%|type=x}}"), "% x");
}
