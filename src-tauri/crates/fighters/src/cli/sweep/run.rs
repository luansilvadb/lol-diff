use fighters::{prepare, Person, Sheets};

use super::finished;
use super::measure::{self, Measures};
use crate::cli::ask::minute_of;

pub const LEVELS: [u8; 4] = [1, 6, 11, 16];

pub struct Row {
    pub champion: String,
    pub level: u8,
    pub item: Option<String>,
    pub id: Option<u32>,
    pub of: Measures,
}

/// Works on `all` with half of the machine, keeping the order.
pub fn shared<T: Sync, R: Send>(all: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().div_ceil(2)).max(1);
    let each = all.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let parts: Vec<_> =
            all.chunks(each).map(|part| scope.spawn(|| part.iter().map(&work).collect::<Vec<R>>())).collect();
        parts.into_iter().flat_map(|part| part.join().unwrap_or_default()).collect()
    })
}

pub fn person(champion: &str, level: u8) -> Person {
    Person { champion: champion.to_string(), level, minute: minute_of(level), alone: true, ..Default::default() }
}

/// Every fighter, and a line for each impossible one.
pub fn everyone(sheets: &Sheets) -> (Vec<Row>, Vec<String>) {
    let items = finished(sheets);
    let mut champions: Vec<&str> = sheets.champions().map(|champion| champion.id.as_str()).collect();
    champions.sort_unstable();
    let done = shared(&champions, |champion| {
        let (mut rows, mut wrong) = (Vec::new(), Vec::new());
        for level in LEVELS {
            let Some(prepared) = prepare(sheets, &person(champion, level)) else {
                wrong.push(format!("{champion}: no sheet"));
                break;
            };
            let bare = std::iter::once(None);
            for item in bare.chain(items.iter().map(Some)) {
                let held: Vec<(u32, f64)> = item.iter().map(|item| (item.id, 0.0)).collect();
                let name = item.map(|item| item.name.clone());
                match measure::of(&prepared.with(&held)) {
                    Ok(of) => rows.push(Row {
                        champion: champion.to_string(),
                        level,
                        item: name,
                        id: item.map(|item| item.id),
                        of,
                    }),
                    Err(why) => wrong.push(format!("{champion} {level} {}: {why}", name.unwrap_or_default())),
                }
            }
        }
        (rows, wrong)
    });
    let mut all = (Vec::new(), Vec::new());
    for (rows, wrong) in done {
        all.0.extend(rows);
        all.1.extend(wrong);
    }
    all
}
