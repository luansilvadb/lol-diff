//! What a fighter did, added up over the fights of a match.

use combat::{
    simulate_explained, simulate_tuned, Contribution, Fighter, Outcome, Scene, SimError, Tuning,
};

use super::kinds::kinds;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Deeds {
    /// Damage dealt to champions, and taken from them.
    pub dealt: f64,
    pub taken: f64,
    pub deaths: f64,
    /// `dealt` as physical, magic and true damage, where it was asked for.
    pub kinds: [f64; 3],
}

impl Deeds {
    pub(super) fn add(&mut self, other: &Deeds, times: f64) {
        self.dealt += other.dealt * times;
        self.taken += other.taken * times;
        self.deaths += other.deaths * times;
        for (sum, more) in self.kinds.iter_mut().zip(other.kinds) {
            *sum += more * times;
        }
    }
}

impl From<&Contribution> for Deeds {
    fn from(done: &Contribution) -> Deeds {
        Deeds {
            dealt: done.damage_dealt,
            taken: done.damage_absorbed,
            deaths: done.deaths,
            kinds: [0.0; 3],
        }
    }
}

/// One fight: what everyone on both sides did.
pub(super) struct Fought {
    pub sides: [Vec<Deeds>; 2],
}

/// How fights are run.
pub(super) type Ring<'a> =
    dyn Fn(Scene, &[Fighter], &[Fighter]) -> Result<Fought, SimError> + Sync + 'a;

fn told(outcome: &Outcome) -> Fought {
    let deeds = |side: &[Contribution]| side.iter().map(Deeds::from).collect();
    Fought {
        sides: [deeds(&outcome.mine), deeds(&outcome.theirs)],
    }
}

/// With these values of the model's knobs.
pub(super) fn tuned(
    tuning: &Tuning,
) -> impl Fn(Scene, &[Fighter], &[Fighter]) -> Result<Fought, SimError> + '_ {
    |scene, mine, theirs| simulate_tuned(scene, mine, theirs, tuning).map(|outcome| told(&outcome))
}

/// What each fighter of both sides dealt in one fight, as physical, magic and true damage.
pub fn damage_kinds(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> Result<[Vec<[f64; 3]>; 2], SimError> {
    let fought = by_kind(scene, mine, theirs)?;
    Ok(fought.sides.map(|side| side.iter().map(|deeds| deeds.kinds).collect()))
}

/// With the model as it is, and the damage told apart by kind: slower.
pub(super) fn by_kind(
    scene: Scene,
    mine: &[Fighter],
    theirs: &[Fighter],
) -> Result<Fought, SimError> {
    let (outcome, parts) = simulate_explained(scene, mine, theirs)?;
    let mut fought = told(&outcome);
    // A stolen ultimate has its owner's hits, not those of the key that takes it.
    let filled = combat::with_stolen([mine, theirs]);
    let sides = filled.as_ref().map_or([mine, theirs], |[mine, theirs]| [mine.as_slice(), theirs.as_slice()]);
    for part in parts {
        let side = usize::from(!part.mine);
        let fighter = sides[side].get(part.fighter);
        let deeds = fought.sides[side].get_mut(part.fighter);
        if let (Some(fighter), Some(deeds)) = (fighter, deeds) {
            for (sum, share) in deeds.kinds.iter_mut().zip(kinds(fighter, part.source)) {
                *sum += part.damage * share;
            }
        }
    }
    Ok(fought)
}
