//! A match as it is kept, and the half it falls in.

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Played {
    /// What tells it from the others. It draws the half of the match, and goes nowhere else.
    #[serde(rename = "k")]
    pub code: String,
    #[serde(rename = "v")]
    pub patch: String,
    /// The five of each side, in the order of `LANES`.
    pub sides: [[String; 5]; 2],
    pub won: usize,
    /// By side and lane, gold and level.
    #[serde(default)]
    pub at14: Option<[[[f64; 2]; 5]; 2]>,
}

/// A number drawn from the code of a match: the same at every run, whatever the order of the file.
fn drawn(code: &str, draw: u64) -> u64 {
    let start = 0xcbf2_9ce4_8422_2325 ^ draw;
    let read = |sum: u64, byte: u8| (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    let mut sum = code.bytes().fold(start, read);
    sum = (sum ^ (sum >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    sum = (sum ^ (sum >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    sum ^ (sum >> 31)
}

impl Played {
    /// Half of the matches are for telling how good a table is, and nothing is measured from them.
    /// Another `draw` hides others.
    pub fn is_hidden(&self, draw: u64) -> bool {
        drawn(&self.code, draw) >> 63 == 1
    }

    /// One of `count` groups of about the same size, whichever half it is in.
    pub(super) fn group(&self, count: u64) -> u64 {
        (drawn(&self.code, 0) >> 20) % count
    }

    /// What it was worth to a side, in wins in 100.
    pub(super) fn wins(&self, side: usize) -> f64 {
        if self.won == side {
            100.0
        } else {
            0.0
        }
    }
}

/// How often the first side wins, in 100, whoever plays: the two halves of the map are not alike.
pub fn first_side(played: &[&Played]) -> f64 {
    let wins: f64 = played.iter().map(|one| one.wins(0)).sum();
    wins / played.len().max(1) as f64
}
