//! Two figures of which only one lands: "takes X instead", "X in the centre, or Y at the edge", an
//! uncharged swing. Summing them would count the ability twice.

use gamedata::kit::{Hit, HitKind, When};
use lazy_regex::regex;

use super::tokens::Tooltip;

// The sentence of the hit's number, by its place, and the words before the number.
fn place<'a>(tooltip: &'a Tooltip, source: &str) -> Option<(usize, &'a str, &'a str)> {
    let marker = format!("@{source}@");
    tooltip.sentences.iter().enumerate().find_map(|(i, s)| {
        let (before, _) = s.text.split_once(&marker)?;
        Some((i, s.text.as_str(), before))
    })
}

fn alike(a: HitKind, b: HitKind) -> bool {
    let damage = |k| matches!(k, HitKind::Physical | HitKind::Magic | HitKind::True);
    a == b || damage(a) && damage(b)
}

// "Damage is increased to X": the same hits, only stronger.
fn as_often(tooltip: &Tooltip, hits: &mut [Hit]) {
    let usual = |h: &Hit| h.when == When::Always && h.count > 1.0;
    for i in 0..hits.len() {
        let Some(found) = hits.get(i).filter(|h| h.when == When::AtBest && h.count == 1.0) else { continue };
        let marker = format!("@{}@", found.source);
        let raised = tooltip.sentences.iter().any(|s| s.text.contains("increased to") && s.text.contains(&marker));
        let kind = found.kind;
        let count = hits.iter().find(|h| usual(h) && alike(h.kind, kind)).map(|h| h.count);
        if let Some((hit, count)) = hits.get_mut(i).zip(count.filter(|_| raised)) {
            hit.count = count;
        }
    }
}

pub fn read(tooltip: &Tooltip, hits: &mut [Hit]) {
    let places: Vec<_> = hits.iter().map(|h| place(tooltip, &h.source)).collect();
    for i in 0..hits.len() {
        let Some(Some((at, sentence, before))) = places.get(i).copied() else { continue };
        let Some(kind) = hits.get(i).map(|h| h.kind) else { continue };
        let lower = sentence.to_lowercase();
        let earlier = |j: usize, same: bool| {
            let found = places.get(j).copied().flatten();
            let near = found.is_some_and(|(other, ..)| if same { other == at } else { other < at });
            near && hits.get(j).is_some_and(|h| alike(h.kind, kind) && h.when == When::Always)
        };
        let replaced = regex!(r"\binstead\b").is_match(&lower) && (0..hits.len()).any(|j| earlier(j, false));
        let either = regex!(r"(?i),? or(?: it deals| deals)? $").is_match(before) && (0..i).any(|j| earlier(j, true));
        let short = regex!(r"\buncharged\b").is_match(&lower);
        if let Some(hit) = hits.get_mut(i).filter(|h| h.when == When::Always) {
            if replaced {
                hit.when = When::AtBest;
            } else if either || short {
                hit.when = When::IfCondition;
            }
        }
    }
    as_often(tooltip, hits);
}
