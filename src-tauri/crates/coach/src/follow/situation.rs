//! A decision as the app would have seen it at that second. What was bought next, how the match ended
//! and every key ranked up later stay out: the engine is never told.

use super::record::{Decision, Someone};
use crate::known::{Item, Match, Seat};

fn seat(one: &Someone) -> Seat {
    let item = |&id: &u32| Item { id, since: None };
    Seat {
        champion: Some(one.champion.clone()),
        lane: one.lane(),
        level: Some(one.level),
        items: Some(one.items.iter().map(item).collect()),
        earned: Some(one.gold),
        ..Seat::default()
    }
}

/// The points spent by `level`, by key.
fn ranks(keys: &str, level: u8) -> Option<[u8; 4]> {
    let mut ranks = [0; 4];
    for key in keys.chars().take(usize::from(level)) {
        let at = key.to_digit(10)?.checked_sub(1)?;
        *ranks.get_mut(at as usize)? += 1;
    }
    (ranks.iter().sum::<u8>() == level).then_some(ranks)
}

/// Everybody but me, on my side and on the other.
fn others(one: &Decision, seat: impl Fn(&Someone) -> Seat) -> [Vec<Seat>; 2] {
    let [mine, theirs] = one.sides();
    let place = one.me % super::record::TEAM;
    let allies = mine.iter().enumerate().filter(|(at, _)| *at != place);
    [
        allies.map(|(_, ally)| seat(ally)).collect(),
        theirs.iter().map(seat).collect(),
    ]
}

/// The match at the second of the decision.
pub fn situation(one: &Decision) -> Match {
    let [allies, enemies] = others(one, seat);
    let me = one.mine();
    let given = |ids: &Vec<u32>| Some(ids.clone()).filter(|ids| !ids.is_empty());
    Match {
        minute: one.minute(),
        me: Seat {
            score: Some(one.before),
            runes: given(&one.runes),
            spells: given(&one.spells),
            ranks: ranks(&one.skill, me.level),
            ..seat(me)
        },
        allies,
        enemies,
        ..Match::default()
    }
}

/// The same match on the screen before it: who plays what, and nothing else.
pub fn draft(one: &Decision) -> Match {
    let named = |one: &Someone| Seat {
        champion: Some(one.champion.clone()),
        lane: one.lane(),
        ..Seat::default()
    };
    let [allies, enemies] = others(one, named);
    Match {
        me: named(one.mine()),
        allies,
        enemies,
        ..Match::default()
    }
}
