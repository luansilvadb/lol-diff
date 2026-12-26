//! Bonuses an ability gives to allies, once the whole sheet is known.

use gamedata::kit::{Ability, Help, Slot, Target, Whom};

/// States of an enemy that are there for the whole team whoever caused them, named among what an
/// ability gives to everyone. No ally gets them.
pub const OF_THE_ENEMY: [&str; 3] = ["Airborne", "Immobilized", "Poisoned"];

/// What an ability gives to somebody on its own side.
pub fn to_friends(ability: &Ability) -> impl Iterator<Item = &Help> {
    ability.helps.iter().filter(|help| !OF_THE_ENEMY.contains(&help.what.as_str()))
}

/// One ally at a time, or everyone near.
fn whom(ability: &Ability, herself_too: bool) -> Whom {
    let said = to_friends(ability).next().map(|help| help.whom);
    let one = matches!(ability.target, Target::Single | Target::Ally) && ability.slot != Slot::P;
    match (herself_too, one) {
        (true, _) if said.is_some_and(|whom| whom != Whom::OtherAlly) => said.unwrap_or_default(),
        (true, true) => Whom::AllyOrSelf,
        (true, false) => Whom::Team,
        (false, true) => Whom::OtherAlly,
        (false, false) => Whom::OtherAllies,
    }
}

/// The words give a bonus to an ally, to the champion, or to both in turn: one bonus is left, with
/// whom it is for beside the heals and shields.
pub fn settle(ability: &mut Ability) {
    let allies: Vec<_> = ability.boosts.iter().filter(|boost| boost.ally).map(|boost| boost.stat).collect();
    for stat in allies {
        let own = ability.boosts.iter().any(|boost| boost.stat == stat && !boost.ally);
        if own {
            ability.boosts.retain(|boost| boost.stat != stat || !boost.ally);
        }
        let what = format!("{stat:?}");
        if !ability.helps.iter().any(|help| help.what == what) {
            let whom = whom(ability, own);
            ability.helps.push(Help { what, whom, within: None });
        }
    }
}
