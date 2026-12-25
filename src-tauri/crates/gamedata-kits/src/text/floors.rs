//! "Deals a minimum of @X@ damage", written in the small print: the floor of the ability's damage.

use gamedata::kit::{Hit, HitKind};
use lazy_regex::regex;

use super::tokens::Tooltip;
use crate::formula::{self, algebra, Context};

pub fn read(ctx: &Context, tooltip: &Tooltip, hits: &mut [Hit]) {
    let said = regex!(r"(?i)\bdeals? a minimum of @([^@]+)@ damage");
    let others = regex!(r"(?i)minion|monster|non-champion");
    let found = tooltip.rules.split('.').filter(|line| !others.is_match(line)).find_map(|line| said.captures(line));
    let Some(marker) = found.and_then(|c| Some(c.get(1)?.as_str())) else {
        return;
    };
    let floor = formula::shown(ctx, marker).ok().and_then(|found| algebra::by_rank(&found.formula));
    let Some(floor) = floor else { return };
    let damage = hits.iter_mut().find(|h| !matches!(h.kind, HitKind::Heal | HitKind::Shield));
    if let Some(hit) = damage {
        hit.formula = algebra::bounded(std::mem::take(&mut hit.formula), floor, Vec::new());
    }
}
