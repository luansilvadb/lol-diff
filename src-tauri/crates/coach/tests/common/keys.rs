//! What an order of the abilities says of itself, read as the matches were and apart from the code
//! that keeps to it.

use coach::tested::Keys;

/// Points in an ability that finish it, for the count.
const FINISHED: u8 = 5;

/// Q, W, E and R as the digits 1 to 4, all in one number.
pub fn number(keys: &str) -> u32 {
    let digit = |key: char| 1 + "QWER".find(key).expect("one of the four") as u32;
    keys.chars().fold(0, |sum, key| 10 * sum + digit(key))
}

/// The ranks after each point.
pub fn at_each_level(order: &str) -> Vec<[u8; 3]> {
    let mut ranks = [0; 3];
    let each = order.chars().map(|key| {
        if let Some(rank) = "QWE".find(key).map(|at| &mut ranks[at]) {
            *rank += 1;
        }
        ranks
    });
    each.collect()
}

/// The first two basic abilities to be finished.
pub fn finished(order: &str) -> u32 {
    let mut left = order.char_indices().filter(|&(at, key)| {
        let before = order[..=at].matches(key).count();
        key != 'R' && before == usize::from(FINISHED)
    });
    let two: String = left.by_ref().take(2).map(|(_, key)| key).collect();
    number(&two)
}

/// An order from the first level on keeps to what was tried.
pub fn check_keys(who: &str, keys: &Keys, order: &str) {
    let pair = finished(order);
    let first = |tried: &u32| tried / 10 == pair / 10;
    assert!(keys.pairs.iter().any(first), "{who}: {order}, first");
    assert!(keys.pairs.contains(&pair), "{who}: {order}, {pair}");
    let start = number(&order[..3]);
    assert!(keys.starts.contains(&start), "{who}: {order}, {start}");
}
