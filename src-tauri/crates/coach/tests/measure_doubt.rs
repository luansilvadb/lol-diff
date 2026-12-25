//! How much an answer moves with what nobody knows exactly. Run as `measure.rs` says.

mod common;

use coach::{Answer, Effort, Item, Match};
use common::measured::{ask, compare, matches, table};
use common::{world, Draw, World};
use fighters::Sheets;

#[test]
#[ignore = "a measurement: run it in release"]
fn twenty_percent_of_gold() {
    let Some(world) = world() else { return };
    let table = table();
    let (mut whole, mut purse, mut first) = (Vec::new(), Vec::new(), First::default());
    let mut adrift = Vec::new();
    let later = matches(world).into_iter().filter(|m| m.minute > 0.0);
    for known in later {
        let (right, _) = ask(&world.sheets, &table, &known, &Effort::default());
        // What I am taken to hold at the usual gold: with it told, only the gold changes.
        let mut held = known.clone();
        let owned = right.previous.owned.iter();
        held.me.items = Some(owned.map(|&id| Item { id, since: None }).collect());
        let (same, _) = ask(&world.sheets, &table, &held, &Effort::default());
        for factor in [0.8, 1.2] {
            let lane = known.me.lane.expect("drawn with a lane");
            let gold = coach::usual_gold(lane, known.minute);
            let with = |known: &Match| {
                let mut other = known.clone();
                other.me.earned = Some(gold * factor);
                ask(&world.sheets, &table, &other, &Effort::default()).0
            };
            whole.push((known.clone(), right.clone(), with(&known)));
            let other = with(&held);
            if first.count(known.minute, [&same, &other], factor) {
                adrift.push((held.clone(), same.clone(), other.clone()));
            }
            purse.push((held.clone(), same.clone(), other));
        }
    }
    let name = "20% less or more gold";
    compare(name, &world.sheets, &table, &whole);
    compare(
        &format!("{name}, my items known"),
        &world.sheets,
        &table,
        &purse,
    );
    println!(
        "first finished item from the same inventory: the same {}, another that the gold finishes at once {}, another for no such reason {}",
        first.same,
        first.natural,
        adrift.len()
    );
    compare("those for no such reason", &world.sheets, &table, &adrift);
}

/// What becomes of the first finished item when only the gold changes.
#[derive(Default)]
struct First {
    same: usize,
    /// Whoever has more gold walks out with another item, which the other could not have paid.
    natural: usize,
}

impl First {
    /// `answers` are to the usual gold and to `factor` times as much. Whether the item changed
    /// without the gold being a reason to.
    fn count(&mut self, minute: f64, answers: [&Answer; 2], factor: f64) -> bool {
        let first = |answer: &Answer| {
            let boots = answer.boots.map(|(id, _)| id);
            answer.order.iter().copied().find(|&id| Some(id) != boots)
        };
        let [usual, other] = answers.map(first);
        let (richer, target) = if factor > 1.0 {
            (answers[1], other)
        } else {
            (answers[0], usual)
        };
        let at_once = |id: u32| {
            let ready = richer.ready.iter().find(|(done, _)| *done == id);
            ready.is_some_and(|(_, at)| *at < minute + 0.5)
        };
        let (same, natural) = (usual == other, target.is_some_and(at_once));
        self.same += usize::from(same);
        self.natural += usize::from(!same && natural);
        !same && !natural
    }
}

/// Every champion with every attribute up to 1% off.
fn shaken(world: &World, draw: &mut Draw) -> Sheets {
    let mut champions = world.champions.clone();
    for champion in &mut champions {
        for (name, value) in &mut champion.stats {
            if name != "attackrange" {
                *value *= 0.99 + 0.02 * draw.below(1001) as f64 / 1000.0;
            }
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/kits/kits.json");
    let kits = std::fs::read_to_string(path).expect("kits.json");
    let kits = serde_json::from_str(&kits).expect("kits.json");
    Sheets::new(&champions, kits, world.gear.clone())
}

#[test]
#[ignore = "a measurement: run it in release"]
fn one_percent_of_noise_and_other_ways_of_asking() {
    let Some(world) = world() else { return };
    let table = table();
    let sheets = shaken(world, &mut Draw::new(1));
    let usual = Effort::default();
    let steady = Effort {
        steady: true,
        ..usual
    };
    let more = Effort {
        lineups: 11,
        ..usual
    };
    let (mut noise, mut calm, mut calm_noise, mut wide) = (vec![], vec![], vec![], vec![]);
    for known in matches(world) {
        let (right, _) = ask(&world.sheets, &table, &known, &usual);
        let (other, _) = ask(&sheets, &table, &known, &usual);
        noise.push((known.clone(), right.clone(), other));
        let (still, _) = ask(&world.sheets, &table, &known, &steady);
        let (other, _) = ask(&sheets, &table, &known, &steady);
        calm.push((known.clone(), right, still.clone()));
        calm_noise.push((known.clone(), still, other));
        let alone = Match {
            allies: Vec::new(),
            enemies: Vec::new(),
            ..known
        };
        let (few, _) = ask(&world.sheets, &table, &alone, &usual);
        let (many, _) = ask(&world.sheets, &table, &alone, &more);
        wide.push((alone, few, many));
    }
    compare("1% of noise", &world.sheets, &table, &noise);
    compare(
        "1% of noise, steady fights",
        &world.sheets,
        &table,
        &calm_noise,
    );
    compare("steady against usual", &world.sheets, &table, &calm);
    compare(
        "11 line-ups against the usual",
        &world.sheets,
        &table,
        &wide,
    );
}
