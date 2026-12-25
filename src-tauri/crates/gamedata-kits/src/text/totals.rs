//! "Maximum damage: X": when the total is a whole number of times the hit beside it, the hit
//! lands that many times.

use gamedata::kit::{Factor, Hit, HitKind, Scope, Stat, Timing, When};
use lazy_regex::regex;

use super::tokens::Tooltip;

// Two unlike champions: a ratio that holds for both holds by construction.
fn value(hit: &Hit, rank: u8, level: u8, other: bool) -> f64 {
    let factor = |f: &Factor| match f {
        Factor::Stat(s) => {
            let base = match s.stat {
                Stat::AbilityPower => 100.0,
                Stat::AttackDamage if s.scope == Scope::Bonus => 50.0,
                Stat::AttackDamage => 150.0,
                Stat::Health | Stat::CurrentHealth | Stat::MissingHealth => 2000.0,
                Stat::Armor | Stat::MagicResist => 80.0,
                _ => 1.0,
            };
            if other {
                base * 3.0 + 7.0
            } else {
                base
            }
        }
        _ => 3.0,
    };
    hit.formula.value(rank, level, &factor) * hit.count
}

fn ratio(total: &Hit, one: &Hit) -> Option<f64> {
    let mut found = None;
    for (rank, level, other) in [(1, 1, false), (1, 1, true), (3, 13, false), (3, 13, true)] {
        let (all, part) = (value(total, rank, level, other), value(one, rank, level, other));
        if part <= 0.0 {
            return None;
        }
        let times = all / part;
        let whole = times.round();
        if !(2.0..=40.0).contains(&whole) || (times - whole).abs() > 0.02 * whole.min(5.0) {
            return None;
        }
        if found.is_some_and(|f| f != whole) {
            return None;
        }
        found = Some(whole);
    }
    found
}

pub fn read(tooltip: &Tooltip, hits: &mut [Hit]) {
    let text = tooltip.sentences.iter().map(|s| s.text.to_lowercase()).collect::<Vec<_>>().join(" ");
    let repeated = regex!(
        r"\b(?:(?:per|each|every) (?:\w+ )?(?:wave|tick|strike|missile|bolt|shot|bounce|spear|blade|orb|sphere|hit)|waves|ticks|bounces|(?:\d+|@[^@]+@|two|three|four|five|six|seven|all|the|these|its|her|his|their|more|multiple|several) (?:\w+ )?(?:times|shots|strikes|missiles|bolts))\b"
    );
    // "Up to 4 more": how many there are is not said.
    let open = regex!(r"\bup to (?:\d+|@[^@]+@) (?:more|additional)\b");
    if !repeated.is_match(&text) || open.is_match(&text) {
        return;
    }
    let damage = |h: &Hit| !matches!(h.kind, HitKind::Heal | HitKind::Shield);
    for kind in [HitKind::Physical, HitKind::Magic, HitKind::True] {
        let landing = |h: &&Hit| damage(h) && h.kind == kind && h.when == When::Always;
        let mut always = hits.iter().filter(landing);
        let (Some(one), None) = (always.next(), always.next()) else { continue };
        let timed = matches!(one.timing, Timing::Instant | Timing::NextAttack);
        let total = hits.iter().find(|h| h.kind == kind && h.when == When::Total);
        let Some(times) = total.filter(|_| timed && one.count == 1.0).and_then(|t| ratio(t, one)) else { continue };
        let source = one.source.clone();
        for hit in hits.iter_mut().filter(|h| h.kind == kind && h.when == When::Always && h.source == source) {
            hit.count = times;
        }
    }
}
