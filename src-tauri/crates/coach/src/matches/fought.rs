//! One fight of a match seen from the side of whoever is looked at, and fighters without a part of
//! what their items give.

use combat::{simulate, Contribution, Fighter, Scene, SimError};

/// Seconds of a fight a death counts for in `combat`.
const DEATH: f64 = 20.0;

/// `full` without the raw defense of its items.
pub(super) fn soft(full: &Fighter, bare: &Fighter) -> Fighter {
    let mut out = full.clone();
    let (mine, none) = (&mut out.stats, &bare.stats);
    mine.health = none.health;
    mine.armor = none.armor;
    mine.magic_resist = none.magic_resist;
    out
}

/// `full` without the numbers of damage of its items.
pub(super) fn blunt(full: &Fighter, bare: &Fighter) -> Fighter {
    let mut out = full.clone();
    let (mine, none) = (&mut out.stats, &bare.stats);
    mine.bonus_attack_damage = none.bonus_attack_damage;
    mine.ability_power = none.ability_power;
    mine.attack_speed = none.attack_speed;
    mine.crit_chance = none.crit_chance;
    mine.lethality = none.lethality;
    mine.armor_pen = none.armor_pen;
    mine.magic_pen = none.magic_pen;
    mine.magic_pen_flat = none.magic_pen_flat;
    out
}

/// The numbers of a fight as my side sees them.
pub(super) struct Fought {
    pub margin: f64,
    /// Seconds lost by dying, by each of mine and by all of theirs.
    pub mine: Vec<f64>,
    pub theirs: f64,
}

/// Fights for my side, whichever of the two it is: the simulator is always told of the two in the
/// same order, so that a bag is not worth more for being on one side.
pub(super) fn fought(
    scene: Scene,
    first: bool,
    mine: &[Fighter],
    theirs: &[Fighter],
) -> Result<Fought, SimError> {
    let lost = |side: &[Contribution]| side.iter().map(|one| DEATH * one.deaths).collect();
    let (margin, mine, theirs): (f64, Vec<f64>, Vec<f64>) = if first {
        let out = simulate(scene, mine, theirs)?;
        (out.margin, lost(&out.mine), lost(&out.theirs))
    } else {
        let out = simulate(scene, theirs, mine)?;
        (-out.margin, lost(&out.theirs), lost(&out.mine))
    };
    let theirs = theirs.iter().sum();
    Ok(Fought {
        margin,
        mine,
        theirs,
    })
}
