//! A real fight with everybody on the field, ready to be fought with any knobs.

use combat::{simulate_tuned, Contribution, Fighter, Scene, SimError, Tuning};

use super::bout::Bout;

/// What the simulator says of a fight, for side 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Said {
    pub margin: f64,
    pub falls: [f64; 2],
}

/// Which side was found by the other, where one was. The outnumbered did not go looking for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Found {
    First,
    Second,
    Either,
}

/// The same fight with everybody on the field, to be fought as often as needed.
pub struct Field {
    pub(super) scene: Scene,
    pub(super) found: Found,
    pub(super) sides: [Vec<Fighter>; 2],
}

impl Field {
    /// How it goes with these knobs.
    pub fn fight(&self, tuning: &Tuning) -> Result<Said, SimError> {
        let once = |first: usize| -> Result<Said, SimError> {
            // The first side of an encounter is the one that is found.
            let (one, two) = (&self.sides[first], &self.sides[1 - first]);
            let fought = simulate_tuned(self.scene, one, two, tuning)?;
            let falls = |side: &[Contribution]| side.iter().map(|one| one.deaths).sum::<f64>();
            let (mine, theirs) = (falls(&fought.mine), falls(&fought.theirs));
            Ok(match first {
                0 => Said {
                    margin: fought.margin,
                    falls: [mine, theirs],
                },
                _ => Said {
                    margin: -fought.margin,
                    falls: [theirs, mine],
                },
            })
        };
        match self.found {
            Found::First => once(0),
            Found::Second => once(1),
            // Nobody knows who found whom: as often one as the other.
            Found::Either => {
                let (a, b) = (once(0)?, once(1)?);
                Ok(Said {
                    margin: (a.margin + b.margin) / 2.0,
                    falls: [0, 1].map(|side: usize| (a.falls[side] + b.falls[side]) / 2.0),
                })
            }
        }
    }
}

impl Bout {
    /// The same fight with what the simulator says of it.
    pub(super) fn said(self, said: Said) -> Bout {
        Bout {
            margin: said.margin,
            falls: said.falls,
            ..self
        }
    }
}
