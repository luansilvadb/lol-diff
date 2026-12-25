//! What each way of mattering is worth, on made-up fights whose answer is known.

mod common;

use coach::clashes::{models, yields, Bout, Channel, Held, Parted, Said, Yields};
use coach::Lane;
use common::Draw;

const FIGHTS: u32 = 8000;

fn unit(draw: &mut Draw) -> f64 {
    2.0 * draw.below(10_001) as f64 / 10_000.0 - 1.0
}

/// Fights of three a side won by gold, by the damage to one, by control and, twice as much as it
/// is said to be worth, by range. Slows are said to matter as much and never do. What comes from
/// healing and from shields is the same thing told twice.
fn fights() -> Vec<Parted> {
    let mut draw = Draw::new(5);
    let at = |channel| Channel::ALL.iter().position(|&one| one == channel);
    let one = |game: u32| {
        let mut parts = [0.0; Channel::ALL.len()];
        let mut said = |channel| {
            let part = unit(&mut draw);
            if let Some(at) = at(channel) {
                parts[at] = part;
            }
            part
        };
        let [control, range, _, shield] = [
            Channel::Control,
            Channel::Range,
            Channel::Slow,
            Channel::SelfShield,
        ]
        .map(&mut said);
        if let Some(at) = at(Channel::SelfHeal) {
            parts[at] = shield;
        }
        let (gold, core) = (unit(&mut draw), unit(&mut draw));
        let odds = gold + core + control + 2.0 * range + 2.0 * shield;
        // The curve from odds to a chance, drawn from.
        let chance = 1.0 / (1.0 + (-odds).exp());
        let won = f64::from(draw.below(10_000) as u32) / 10_000.0 < chance;
        let held = || Held {
            champion: "Ann".to_string(),
            lane: Lane::Middle,
            items: Vec::new(),
        };
        let bout = Bout {
            game: game / 4,
            tier: "GOLD".to_string(),
            minute: 20.0,
            people: [(); 2].map(|()| (0..3).map(|_| held()).collect()),
            gold: [(0.5 * gold).exp(), 1.0].map(|side| 10_000.0 * side),
            levels: [30.0, 30.0],
            margin: 0.0,
            falls: [1.0, 1.0],
            fell: if won { [0.0, 1.0] } else { [1.0, 0.0] },
        };
        Parted {
            bout,
            whole: core + parts.iter().sum::<f64>(),
            core,
            parts,
        }
    };
    (0..FIGHTS).map(one).collect()
}

fn gives(kind: &Yields, name: &str) -> (f64, f64) {
    let found = kind.channels.iter().find(|one| one.name.contains(name));
    let found = found.unwrap_or_else(|| panic!("{name} is not told"));
    (found.beside_all.mean, found.beside_all.doubt)
}

#[test]
fn each_channel_gives_what_it_is_really_worth() {
    let all = yields(&fights());
    // Three a side, and the same again among those of three or more.
    assert_eq!(all.len(), 2);
    for (name, real) in [("control", 1.0), ("range", 2.0), ("slows", 0.0)] {
        let (mean, doubt) = gives(&all[0], name);
        assert!((mean - real).abs() < 1.5 * doubt, "{name}: {mean:.2}");
        assert!(doubt < 0.2, "{name}: ±{doubt:.2}");
    }
    let core = all[0].core;
    assert!((core.mean - 1.0).abs() < 1.5 * core.doubt, "{core:?}");
}

#[test]
fn what_cannot_be_told_apart_is_told_as_one() {
    let all = yields(&fights());
    let names: Vec<&str> = all[0].channels.iter().map(|c| c.name.as_str()).collect();
    let joined = names.iter().find(|name| name.contains("own healing"));
    assert!(joined.is_some_and(|name| name.contains("own shields")));
    // Between the two of them they come to what they are worth together, and once.
    let (mean, doubt) = gives(&all[0], "own healing");
    assert!((mean - 1.0).abs() < 1.5 * doubt, "{mean:.2} ±{doubt:.2}");
    // Whatever moves no fight is not told at all.
    assert!(!names.iter().any(|name| name.contains("dashes")));
}

#[test]
fn a_fight_is_called_by_what_it_says_of_those_in_which_somebody_falls() {
    let said = |falls: [f64; 2]| Said { margin: 4.0, falls };
    // A fifth of a death ahead, where somebody nearly always falls and where they seldom do.
    assert!((said([5.0, 5.0]).deaths() - 0.2).abs() < 1e-3);
    let seldom = said([0.05, 0.05]).deaths();
    assert!((seldom - 0.2 / (1.0 - (-0.1_f64).exp())).abs() < 1e-9);
    // One in which nobody ever does is not blown up without end.
    assert!(said([0.0, 0.0]).deaths() <= 10.0);
    // So of two with the same margin the one with fewer falls is the surer guess.
    let mut bouts: Vec<Bout> = fights().into_iter().map(|one| one.bout).collect();
    for (at, bout) in bouts.iter_mut().enumerate() {
        bout.margin = if bout.won() { 4.0 } else { -3.0 };
        bout.falls = if at % 2 == 0 { [1.0; 2] } else { [0.1; 2] };
    }
    let judged = models(&bouts);
    let sure = |rest: usize| {
        let all = bouts.iter().zip(&judged).enumerate();
        let mut won = all.filter(|(at, (bout, _))| at % 2 == rest && bout.won());
        won.next().map(|(_, (_, judged))| judged.simulator)
    };
    assert!(sure(1) > sure(0));
}
