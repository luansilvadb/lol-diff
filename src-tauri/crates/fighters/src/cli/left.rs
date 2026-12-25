//! What the translation leaves out, counted.

use std::collections::BTreeMap;

use fighters::{prepare, LeftOut, Sheets, Why};

use super::sweep::{finished, person};
use super::{files, Done};

/// `left-out [champions | items]`: the totals by reason, then a line for each champion or item.
pub fn left_out(which: &[&str]) -> Done {
    let sheets = files::sheets()?;
    let all = which.is_empty();
    if all || which.contains(&"champions") {
        let mut ids: Vec<&str> = sheets.champions().map(|champion| champion.id.as_str()).collect();
        ids.sort_unstable();
        // The last level knows every key.
        let of = |id: &&str| {
            let left = prepare(&sheets, &person(id, 18)).map(|p| p.left_out().to_vec()).unwrap_or_default();
            (id.to_string(), left)
        };
        report("champions", ids.iter().map(of).collect());
    }
    if all || which.contains(&"items") {
        report("items", items(&sheets));
    }
    Ok(())
}

/// In the hands of whoever leaves the most out, so that nothing hides behind a condition.
fn items(sheets: &Sheets) -> Vec<(String, Vec<LeftOut>)> {
    let hands: Vec<_> = ["Ahri", "Garen", "Jinx", "Soraka"]
        .iter()
        .filter_map(|id| {
            let mut person = person(id, 14);
            person.alone = false;
            prepare(sheets, &person)
        })
        .collect();
    let of = |id: u32| {
        let mut left: Vec<LeftOut> = Vec::new();
        for one in hands.iter().flat_map(|owner| owner.item_left_out(id)) {
            if !left.iter().any(|known| known.what == one.what && known.from == one.from) {
                left.push(one);
            }
        }
        left
    };
    finished(sheets).iter().map(|item| (item.name.clone(), of(item.id))).collect()
}

fn report(name: &str, lines: Vec<(String, Vec<LeftOut>)>) {
    let mut reasons: BTreeMap<String, (usize, bool)> = BTreeMap::new();
    for left in lines.iter().flat_map(|(_, left)| left) {
        reasons.entry(format!("{:?}", left.why)).or_insert((0, left.why.is_missing())).0 += 1;
    }
    println!("{name}: {}", lines.len());
    for (why, (count, missing)) in &reasons {
        println!("  {count:>4} {why}{}", if *missing { "" } else { " (counted, by a guess)" });
    }
    let missing = |left: &Vec<LeftOut>| left.iter().filter(|one| one.why.is_missing()).count();
    let mut lines: Vec<_> = lines.into_iter().filter(|(_, left)| missing(left) > 0).collect();
    lines.sort_by_key(|(_, left)| std::cmp::Reverse(missing(left)));
    for (who, left) in &lines {
        let gone: Vec<String> = left.iter().filter(|one| one.why != Why::Guessed).map(ToString::to_string).collect();
        println!("{who} ({}): {}", missing(left), gone.join("; "));
    }
}
