//! Real fights fought again, once whole and once without each channel.

use combat::{Fighter, Tuning};
use fighters::Sheets;

use super::{without, Channel};
use crate::clashes::bout::Bout;
use crate::clashes::field::{Field, Said};
use crate::clashes::read::{each, Reading, Told};
use crate::typical::Typical;

pub(super) const CHANNELS: usize = Channel::ALL.len();

/// A fight with what the simulator makes of each channel, in deaths for each pair of people who
/// can meet.
#[derive(Clone, Debug)]
pub struct Parted {
    pub bout: Bout,
    pub whole: f64,
    /// With every channel taken away.
    pub core: f64,
    /// How much less it is without each of them, by the order of `Channel::ALL`.
    pub parts: [f64; CHANNELS],
}

/// The fights of a folder, each fought once whole and once without each channel.
pub fn parted(
    data: (&Sheets, &Typical),
    reading: &Reading,
    tuning: &Tuning,
) -> Result<(Vec<Parted>, Told), String> {
    each(data, reading, &|bout, field| {
        let fought = |channels: &[Channel]| -> Result<Said, String> {
            let sides = field.sides.each_ref().map(|side| {
                let bare = |one: &Fighter| {
                    let all = channels.iter();
                    all.fold(one.clone(), |one, &channel| {
                        without(&one, channel, side.len() == 1)
                    })
                };
                side.iter().map(bare).collect()
            });
            let (scene, found) = (field.scene, field.found);
            let field = Field {
                scene,
                found,
                sides,
            };
            field.fight(tuning).map_err(|e| e.to_string())
        };
        let whole = field.fight(tuning).map_err(|e| e.to_string())?;
        let bout = bout.said(whole);
        let pairs = bout.pairs();
        let mut parts = [0.0; CHANNELS];
        for (part, channel) in parts.iter_mut().zip(Channel::ALL) {
            *part = (whole.deaths() - fought(&[channel])?.deaths()) / pairs;
        }
        Ok(Parted {
            whole: whole.deaths() / pairs,
            core: fought(&Channel::ALL)?.deaths() / pairs,
            bout,
            parts,
        })
    })
}
