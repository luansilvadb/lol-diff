//! The matches everybody is tried in.

use crate::draw::Draw;

/// By side and lane, the place of a champion among those who play the lane.
pub type Teams = [[usize; 5]; 2];

/// A lane's champions in a drawn order, dealt until none is left and then drawn again: whoever is
/// tried meets each of them as often, give or take one.
#[derive(Default)]
struct Deck(Vec<usize>);

impl Deck {
    /// The next one that is not in the match yet; those passed over stay for the next match.
    fn deal(&mut self, draw: &mut Draw, pool: &[&str], taken: &[&str]) -> usize {
        let free = |at: &usize| !taken.contains(&pool[*at]);
        if !self.0.iter().any(free) {
            self.0.extend(draw.shuffled(pool.len()));
        }
        let found = self.0.iter().position(free);
        self.0.remove(found.unwrap_or_default())
    }
}

/// How often anybody is picked in real matches has no say: all who play a lane come up alike.
pub(super) fn drawn(pools: &[Vec<&str>; 5], matches: usize, seed: u64) -> Vec<Teams> {
    let mut draw = Draw::new(seed);
    let mut decks: [[Deck; 5]; 2] = Default::default();
    let one = |_| {
        let mut taken: Vec<&str> = Vec::with_capacity(10);
        let mut teams = Teams::default();
        for (decks, team) in decks.iter_mut().zip(&mut teams) {
            for ((deck, pool), seat) in decks.iter_mut().zip(pools).zip(team) {
                *seat = deck.deal(&mut draw, pool, &taken);
                taken.push(pool[*seat]);
            }
        }
        teams
    };
    (0..matches).map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_is_met_as_often_and_nobody_twice_in_a_match() {
        let top = vec!["A", "B", "C", "D"];
        // D plays two lanes, and is never in both at once.
        let pools = [
            top,
            vec!["D", "E", "F"],
            vec!["G", "H"],
            vec!["I", "J"],
            vec!["K", "L"],
        ];
        let all = drawn(&pools, 120, 7);
        let mut met = [0; 4];
        for teams in &all {
            let names = teams.iter().flat_map(|team| team.iter().zip(&pools));
            let mut names: Vec<&str> = names.map(|(&at, pool)| pool[at]).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), 10, "{teams:?}");
            met[teams[1][0]] += 1;
        }
        assert!(met.iter().all(|times| (28..=32).contains(times)), "{met:?}");
        assert_eq!(all, drawn(&pools, 120, 7));
        assert_ne!(all, drawn(&pools, 120, 8));
    }
}
