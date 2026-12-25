//! Every champion bare at four levels, and every finished item in a few hands: nothing impossible
//! comes out. The command `sweep` does the same with every pair and looks at the ends.

mod common;
#[allow(dead_code)]
#[path = "../src/cli/sweep/measure.rs"]
mod measure;

use common::{each, person, sheets};
use fighters::prepare;
use gamedata::gear::{Category, ItemSheet};

fn champions() -> Vec<&'static str> {
    let mut ids: Vec<&str> = sheets().champions().map(|champion| champion.id.as_str()).collect();
    ids.sort_unstable();
    ids
}

fn finished() -> Vec<&'static ItemSheet> {
    use Category::{Boots, BootsUpgrade, Epic, Legendary, Support, Transformed};
    let kept = [Boots, BootsUpgrade, Epic, Legendary, Support, Transformed];
    sheets().items().filter(|item| kept.contains(&item.category)).collect()
}

#[test]
fn every_champion_makes_a_possible_fighter_at_every_level() {
    assert!(champions().len() > 170);
    each(&champions(), |id| {
        for level in [1, 6, 11, 16] {
            let prepared = prepare(sheets(), &person(id, level)).unwrap_or_else(|| panic!("{id} has no sheet"));
            measure::of(&prepared.with(&[])).unwrap_or_else(|why| panic!("{id} at {level}: {why}"));
        }
    });
}

#[test]
fn every_finished_item_makes_a_possible_fighter() {
    let champions = champions();
    let numbered: Vec<_> = finished().into_iter().enumerate().collect();
    each(&numbered, |(n, item)| {
        // Different hands for each item, and every champion holds a few.
        for id in champions.iter().skip(*n % 17).step_by(17) {
            let prepared = prepare(sheets(), &person(id, 16)).unwrap_or_else(|| panic!("{id} has no sheet"));
            measure::of(&prepared.with(&[(item.id, 0.0)]))
                .unwrap_or_else(|why| panic!("{id} with {}: {why}", item.name));
        }
    });
}

/// The simulator follows one factor of a product and holds the other where it started, so a share of
/// missing health times attack damage would be nothing for the whole fight.
#[test]
fn no_amount_multiplies_two_things_that_move() {
    use combat::{Effect, Formula, Stat};
    let moves = |(stat, _, target): (Stat, combat::Scope, bool)| match stat {
        Stat::AttackDamage | Stat::AbilityPower => !target,
        Stat::CurrentHealth | Stat::MissingHealth | Stat::CurrentHealthFraction | Stat::MissingHealthFraction => true,
        _ => false,
    };
    let health = |stat| !matches!(stat, Stat::AttackDamage | Stat::AbilityPower);
    let fine = |amount: &Formula| {
        amount.terms.iter().all(|term| {
            let first = (term.stat, term.scope, term.target);
            term.times.is_none_or(|second| !(moves(first) && moves(second) && (health(first.0) || health(second.0))))
        })
    };
    let held: Vec<(u32, f64)> = finished().iter().map(|item| (item.id, 0.0)).collect();
    each(&champions(), |id| {
        let prepared = prepare(sheets(), &person(id, 16)).unwrap_or_else(|| panic!("{id} has no sheet"));
        // Every item at once is no build, but it is every formula.
        let fighter = prepared.with(&held);
        let set_off = fighter.effects.iter().filter_map(|effect| match effect {
            Effect::Triggered { does, .. } => Some(&**does),
            _ => None,
        });
        for ability in fighter.abilities.iter().chain(set_off) {
            assert!(ability.packets.iter().all(|packet| fine(&packet.amount)), "{id}: {:?}", ability.packets);
        }
        for effect in &fighter.effects {
            let hits: &[combat::Strike] = match effect {
                Effect::OnHit { damage, .. } => {
                    assert!(fine(damage), "{id}: {damage:?}");
                    &[]
                }
                Effect::EveryNth { hits, .. } | Effect::Mark { hits, .. } | Effect::AfterCast { hits, .. } => hits,
                _ => &[],
            };
            assert!(hits.iter().all(|hit| fine(&hit.damage)), "{id}: {hits:?}");
        }
    });
}

#[test]
fn every_finished_item_helps_somebody() {
    let hands = ["Garen", "Jinx", "Ahri", "Soraka", "Ornn", "Zed"].map(|id| {
        let mut person = person(id, 16);
        person.alone = false;
        prepare(sheets(), &person).expect("a champion with a sheet")
    });
    let margin = |fighter: combat::Fighter| {
        let (mine, theirs) = ([fighter, measure::enemy()], [measure::enemy(), measure::mender()]);
        combat::simulate_steady(combat::Scene::TeamFight, &mine, &theirs).expect("a fight").margin
    };
    let bare: Vec<f64> = hands.iter().map(|owner| margin(owner.with(&[]))).collect();
    let helps = |item: &ItemSheet| {
        hands.iter().zip(&bare).any(|(owner, bare)| margin(owner.with(&[(item.id, 0.0)])) > bare + 0.02)
    };
    each(&finished(), |item| assert!(helps(item), "{} changes nothing", item.name));
}
