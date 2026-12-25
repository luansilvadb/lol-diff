//! A base stat the champions differ in, read as zero for nearly all of them: the source writes it
//! wrong, or its field is no longer the one read, and every record would still look sound.

use std::collections::BTreeSet;

use gamedata::Champion;

use super::{Database, Reasons};
use crate::limits::{MAX_CHAMPIONS_WITH_A_ZEROED_STAT, MIN_CHAMPIONS_TO_TELL};

/// Not one of the contract's codes: the app keeps a code it does not know as it is.
pub const STAT_ZEROED: &str = "stat-zeroed";

/// Stats no champion has a base value of.
const ALWAYS_ZERO: [&str; 2] = ["crit", "critperlevel"];

// The stats, of those named, that nearly every champion lacks or has at zero, with how many do.
fn zeroed<'a>(champions: &[Champion], names: &BTreeSet<&'a str>) -> Vec<(&'a str, usize)> {
    if champions.len() < MIN_CHAMPIONS_TO_TELL {
        return Vec::new();
    }
    let without = |name: &str| champions.iter().filter(|c| c.stats.get(name).is_none_or(|&value| value == 0.0)).count();
    let most = champions.len() as f64 * MAX_CHAMPIONS_WITH_A_ZEROED_STAT;
    names.iter().map(|&name| (name, without(name))).filter(|&(_, count)| count as f64 > most).collect()
}

/// A stat the published database already has at zero is no news: holding would keep that one.
pub(super) fn check(published: Option<&Database>, db: &Database, reasons: &mut Reasons) {
    let champions = db.champions.iter().chain(published.into_iter().flat_map(|published| &published.champions));
    let names: BTreeSet<&str> = champions
        .flat_map(|champion| champion.stats.keys().map(String::as_str))
        .filter(|name| !ALWAYS_ZERO.contains(name))
        .collect();
    let already = published.map(|published| zeroed(&published.champions, &names)).unwrap_or_default();
    for (name, count) in zeroed(&db.champions, &names) {
        if !already.iter().any(|&(known, _)| known == name) {
            let case = format!("{name} is zero for {count} of {} champions", db.champions.len());
            reasons.add(STAT_ZEROED, name, case);
        }
    }
}
