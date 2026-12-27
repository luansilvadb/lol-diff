use combat::{Effect, Rule};

use super::common;

// An empowered key is built from two parts, its blow and its repeat: two rules for one count would
// land the blow twice.
#[test]
fn an_empowered_key_is_one_count() {
    for (champion, every) in [("Pantheon", 5), ("Rengar", 4), ("Seraphine", 2)] {
        let made = common::fighter(&common::at_11(champion), &[]);
        let counts = |effect: &&Effect| matches!(effect, Effect::EveryNth { every: found, .. } if *found == every);
        assert_eq!(made.effects.iter().filter(counts).count(), 1, "{champion}: {:?}", made.effects);
    }
}

#[test]
fn an_empowered_count_that_is_kept_comes_ready_once() {
    let made = common::fighter(&common::at_11("Pantheon"), &[]);
    let ready = |effect: &&Effect| matches!(effect, Effect::Rule(Rule::ComesCounted { .. }));
    assert_eq!(made.effects.iter().filter(ready).count(), 1, "{:?}", made.effects);
}
