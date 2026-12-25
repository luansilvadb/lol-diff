//! Made-up matches: the real ones are somebody's and stay out of the code.

use coach::facts::{replays, Played, Player, Replay};
use coach::usual_gold;
use combat::Tuning;
use gamedata::Champion;

use super::compare::finished;
use super::{team, Draw, World, LANES};

/// Another test file may be running beside this one.
pub const THREADS: usize = 4;

/// Matches between drawn champions, holding drawn items.
pub fn drawn(world: &World, draw: &mut Draw, count: usize) -> Vec<Played> {
    drawn_among(world, draw, count, |_| true)
}

pub fn drawn_among(
    world: &World,
    draw: &mut Draw,
    count: usize,
    keep: impl Fn(&Champion) -> bool,
) -> Vec<Played> {
    let items: Vec<u32> = finished(world).map(|item| item.id).collect();
    let mut side = |number: u32| -> Vec<Player> {
        let seats = team(world, draw, &keep).into_iter().zip(LANES);
        let player = |(seat, (lane, name)): (coach::Seat, (coach::Lane, &str))| Player {
            team: number,
            lane: name.to_string(),
            champion: seat.champion.unwrap_or_default(),
            level: 15,
            items: (0..3).map(|_| *draw.from(&items)).collect(),
            spells: vec![4, if lane == coach::Lane::Jungle { 11 } else { 14 }],
            gold: usual_gold(lane, 28.0) * (0.8 + 0.4 * draw.below(100) as f64 / 100.0),
            d: 5.0,
            damage_to_champions: 20_000.0,
            damage_taken: 25_000.0,
            ..Player::default()
        };
        seats.map(player).collect()
    };
    let one = |_| Played {
        minutes: 28.0,
        tier: String::new(),
        players: [side(100), side(200)].concat(),
        kills: Vec::new(),
    };
    (0..count).map(one).collect()
}

pub fn ready(world: &World, played: &[Played]) -> Vec<Replay> {
    let (good, bad) = replays(&world.sheets, &world.typical, played, THREADS);
    assert!(bad.is_empty(), "{bad:?}");
    good
}

/// The same matches, ending as the simulator has them end with `tuning`, a little blurred.
pub fn ended(world: &World, played: &[Played], tuning: &Tuning, draw: &mut Draw) -> Vec<Played> {
    let mut out = played.to_vec();
    for (one, replay) in out.iter_mut().zip(ready(world, played)) {
        let shares = replay.shares(tuning).expect("no fight is refused");
        for (seat, player) in one.players.iter_mut().enumerate() {
            let mut told = |measure: usize, total: f64| {
                let blur = 0.95 + 0.1 * draw.below(1001) as f64 / 1000.0;
                shares[measure][seat].map(|share| share * total * blur)
            };
            player.damage_to_champions = told(0, 90_000.0).unwrap_or(0.0);
            player.damage_taken = told(1, 90_000.0).unwrap_or(40_000.0);
            player.d = told(2, 30.0).unwrap_or(0.0);
        }
    }
    out
}
