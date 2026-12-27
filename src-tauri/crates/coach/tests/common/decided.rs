//! Purchases of made-up matches, of which it is known what wins them.

use coach::draft::Strength;
use coach::follow::{hidden, Decision, Made, Someone, Teller, Told, Weighed, TEAM};
use coach::matches::Class;

use super::drawn::Dice;

/// Two finished items: most people make the first one.
pub const USUAL: u32 = 1;
pub const OTHER: u32 = 2;
pub const SEED: u64 = 1;

const LANES: [&str; TEAM] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

/// How matches go.
#[derive(Clone, Copy, Debug)]
pub struct World {
    /// Chances in a hundred that the other item adds to a victory.
    pub worth: f64,
    /// Those that each thousand of gold ahead adds.
    pub lead: f64,
    /// Out of a hundred, how many more make the other item for each thousand of gold ahead.
    pub greedy: f64,
}

/// `count` purchases of one champion, each in its own match.
pub fn decisions(world: World, count: usize, seed: u64) -> Vec<Decision> {
    let mut draw = Dice::new(seed);
    (0..count).map(|n| decision(world, n, &mut draw)).collect()
}

fn decision(world: World, n: usize, draw: &mut Dice) -> Decision {
    let ahead = 6.0 * draw.share() - 3.0;
    let other = 100.0 * draw.share() < 35.0 + world.greedy * ahead;
    let worth = if other { world.worth } else { 0.0 };
    let won = 100.0 * draw.share() < 50.0 + world.lead * ahead + worth;
    let one = |at: usize| Someone {
        champion: format!("Champion{at}"),
        lane: LANES[at % TEAM].to_string(),
        gold: 5000.0 + if at == 2 { 1000.0 * ahead } else { 0.0 },
        level: 9,
        items: Vec::new(),
    };
    Decision {
        game: format!("{:x}", 7919 * (n + 1)),
        tier: "high".to_string(),
        me: 2,
        slot: 1,
        at: 600.0 + 60.0 * draw.share(),
        people: (0..2 * TEAM).map(one).collect(),
        pick: if other { OTHER } else { USUAL },
        win: u8::from(won),
        lead: [
            Some(1000.0 * ahead),
            None,
            Some(1000.0 * ahead + 10.0 * worth),
        ],
        ..Decision::default()
    }
}

/// What is told of them where the engine goes for what `best` says, and makes `worth` of the other
/// item over the usual one, in seconds a minute.
pub fn told(all: &[Decision], best: impl Fn(&Decision, u32) -> u32, worth: f64) -> Vec<Told> {
    let strength = Strength::default();
    let mut teller = Teller::new(&strength, SEED);
    let made = Made::of(all, SEED);
    let one = |one: &Decision| {
        let half = hidden(one.key(), SEED);
        let usual = made.usual(one.lane(), one.slot, half, |_| true)?;
        let said = Weighed {
            best: Some(best(one, usual)),
            close: vec![(USUAL, 10.0), (OTHER, 10.0 + worth)],
            choices: 2,
        };
        teller.told((one, usual), Class::default(), &made, &said)
    };
    all.iter().filter_map(one).collect()
}
