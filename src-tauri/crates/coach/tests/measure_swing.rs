//! Whether the plan swings with a little gold more or less, and why where it does. Run as
//! `measure.rs` says.

mod common;

use coach::{appraise_match, Answer, Item, Match};
use common::measured::{ask, compare, effort, matches, table};
use common::world;

/// Share of the gain that tells two orders apart: closer than this they are as good as each other,
/// going by what the search itself loses against a much larger one.
const CLEARLY: f64 = 0.03;

/// The pair everyone may buy first, on the way to any other.
const BASIC_BOOTS: u32 = 1001;

/// The first finished item of an answer.
fn target(answer: &Answer) -> Option<u32> {
    let boots = answer.boots.map(|(id, _)| id);
    let item = |id: &u32| *id != BASIC_BOOTS && Some(*id) != boots;
    answer.order.iter().copied().find(item)
}

#[test]
#[ignore = "a measurement: run it in release"]
fn twenty_percent_of_gold() {
    let Some(world) = world() else { return };
    let table = table();
    let (mut purse, mut first, mut adrift) = (Vec::new(), First::default(), Vec::new());
    let later = matches(world).into_iter().filter(|m| m.minute > 0.0);
    for known in later {
        let (right, _) = ask(&world.sheets, &table, &known, &effort());
        // What I am taken to hold at the usual gold: with it told, only the gold changes.
        let mut held = known.clone();
        let owned = right.previous.owned.iter();
        held.me.items = Some(owned.map(|&id| Item { id, since: None }).collect());
        let (same, _) = ask(&world.sheets, &table, &held, &effort());
        for factor in [0.8, 1.2] {
            let lane = known.me.lane.expect("drawn with a lane");
            let mut changed = held.clone();
            changed.me.earned = Some(coach::usual_gold(lane, known.minute) * factor);
            let (other, _) = ask(&world.sheets, &table, &changed, &effort());
            if first.count(known.minute, [&same, &other], factor) {
                let orders = [same.order.clone(), other.order.clone()];
                let worth = |known: &Match| {
                    let all = appraise_match(&world.sheets, &table, known, &effort(), &orders);
                    all.expect("a sheet")
                };
                let (usual, now) = (worth(&held), worth(&changed));
                println!(
                    "{:?} at {} with {factor}: usual gold {:.3} against {:.3}, this gold {:.3} against {:.3}\n   {:?}\n   {:?}",
                    known.me.champion, known.minute, usual[0], usual[1], now[0], now[1], orders[0], orders[1]
                );
                let gain = |a: f64, b: f64| (a - b) / a.max(1.0);
                if gain(usual[0], usual[1]).min(gain(now[1], now[0])) > CLEARLY {
                    first.better += 1;
                } else {
                    adrift.push((held.clone(), same.clone(), other.clone()));
                }
            }
            purse.push((held.clone(), same.clone(), other));
        }
    }
    let name = "20% less or more gold, my items known";
    compare(name, &world.sheets, &table, &purse);
    println!(
        "first finished item: the same {}, another that the gold finishes at once {}, another clearly better with that gold {}, another for no such reason {}",
        first.same,
        first.natural,
        first.better,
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
    /// Each of the two is clearly the better one with the gold it was chosen for.
    better: usize,
}

impl First {
    /// `answers` are to the usual gold and to `factor` times as much. Whether the item changed
    /// without the gold being a reason to.
    fn count(&mut self, minute: f64, answers: [&Answer; 2], factor: f64) -> bool {
        let [usual, other] = answers.map(target);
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
