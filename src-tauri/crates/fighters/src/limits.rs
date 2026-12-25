//! The simulator takes so many abilities and triggered effects and no more: what is past that goes,
//! the last ones first, and is told to whoever asks where things came from.

use combat::Effect;

use crate::assemble::Origins;
use crate::left_out::{LeftOut, Why};

/// Most abilities and most triggered effects the simulator takes.
pub(crate) const MOST: usize = 12;

fn dropped(from: &str, what: &str) -> LeftOut {
    LeftOut::new(from, what, Why::NoRoom, 0.0)
}

/// Of `all` abilities, the first ones stayed.
pub(crate) fn fit_abilities(all: usize, origins: Option<&mut Origins>) {
    let Some(origins) = origins.filter(|_| all > MOST) else { return };
    let gone = origins.abilities.split_off(MOST.min(origins.abilities.len()));
    origins.dropped.extend(gone.iter().map(|from| dropped(from, "ability")));
}

pub(crate) fn fit_triggered(effects: &mut Vec<Effect>, origins: Option<&mut Origins>) {
    let triggered = |effect: &Effect| matches!(effect, Effect::Triggered { .. });
    if effects.iter().filter(|effect| triggered(effect)).count() <= MOST {
        return;
    }
    let mut seen = 0;
    let fits: Vec<bool> = effects
        .iter()
        .map(|effect| {
            seen += usize::from(triggered(effect));
            !triggered(effect) || seen <= MOST
        })
        .collect();
    let mut kept = fits.iter();
    effects.retain(|_| kept.next().copied().unwrap_or(true));
    let Some(origins) = origins else { return };
    let gone = origins.effects.iter().zip(&fits).filter(|(_, fits)| !**fits);
    origins.dropped.extend(gone.map(|(from, _)| dropped(from, "triggered effect")));
    let mut kept = fits.iter();
    origins.effects.retain(|_| kept.next().copied().unwrap_or(true));
}
