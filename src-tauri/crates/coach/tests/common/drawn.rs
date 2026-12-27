//! Matches drawn at random, of champions whose strength the test decides.

use coach::draft::measure::Played;

/// The same numbers at every run.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    pub fn below(&mut self, count: usize) -> usize {
        (self.next() >> 33) as usize % count
    }

    /// From 0 to 1.
    pub fn share(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// Around 0, two in three within 1 of it.
    fn bell(&mut self) -> f64 {
        (0..12).map(|_| self.share()).sum::<f64>() - 6.0
    }
}

/// What the champions of a test are worth. `T0` to `T5` play the top lane, `J0` the jungle...
pub struct World {
    /// Wins in 100 over the others, and gold at 14 minutes.
    pub own: fn(&str, usize) -> [f64; 2],
    /// Gold the first has over the second beyond that, which brings one win in 100 for each 50.
    pub pair: fn(&str, &str) -> f64,
    /// Wins in 100 of a whole team over what its champions bring.
    pub team: fn(&[String; 5]) -> f64,
}

pub const PATCHES: usize = 6;
/// By lane.
pub const NAMES: [&str; 5] = ["T", "J", "M", "B", "S"];

pub fn alike(_: &str, _: usize) -> [f64; 2] {
    [0.0, 0.0]
}

pub fn no_pair(_: &str, _: &str) -> f64 {
    0.0
}

pub fn no_team(_: &[String; 5]) -> f64 {
    0.0
}

/// `count` matches, as many of each patch.
pub fn matches(world: &World, count: usize, seed: u64) -> Vec<Played> {
    let mut dice = Dice::new(seed);
    let one = |at: usize| {
        let patch = 1 + at * PATCHES / count;
        let mut sides = [0, 1].map(|_| NAMES.map(|lane| format!("{lane}{}", dice.below(6))));
        for seat in 0..5 {
            while sides[1][seat] == sides[0][seat] {
                sides[1][seat] = format!("{}{}", NAMES[seat], dice.below(6));
            }
        }
        let mut chance = 50.0 + (world.team)(&sides[0]) - (world.team)(&sides[1]);
        let mut at14 = [[[5000.0, 9.0]; 5]; 2];
        for seat in 0..5 {
            let [mine, theirs] = [&sides[0][seat], &sides[1][seat]];
            let [me, other] = [mine, theirs].map(|id| (world.own)(id, patch));
            let pair = (world.pair)(mine, theirs) - (world.pair)(theirs, mine);
            chance += me[0] - other[0] + pair / 50.0;
            at14[0][seat][0] += me[1] - other[1] + pair + 600.0 * dice.bell();
        }
        Played {
            code: format!("CODE{seed}-{at}"),
            patch: format!("16.{patch}"),
            won: usize::from(100.0 * dice.share() >= chance),
            at14: Some(at14),
            sides,
        }
    };
    (0..count).map(one).collect()
}
