//! Reads a file of matches one at a time: the public ones are thirty megabytes, and most questions
//! are answered by a few hundred of them.

use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::de::{Deserializer, SeqAccess, Visitor};

use super::Played;
use crate::draw::Draw;

/// Ranks put together: each alone has too few matches to tell from chance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Low,
    Middle,
    High,
}

impl Tier {
    pub const ALL: [Tier; 3] = [Tier::Low, Tier::Middle, Tier::High];

    pub fn name(self) -> &'static str {
        match self {
            Tier::Low => "iron to silver",
            Tier::Middle => "gold to emerald",
            Tier::High => "diamond and up",
        }
    }

    /// The group of a rank as the game names it; `None` when there is none.
    pub fn of(rank: &str) -> Option<Tier> {
        Some(match rank {
            "IRON" | "BRONZE" | "SILVER" => Tier::Low,
            "GOLD" | "PLATINUM" | "EMERALD" => Tier::Middle,
            "DIAMOND" | "MASTER" | "GRANDMASTER" | "CHALLENGER" => Tier::High,
            _ => return None,
        })
    }
}

/// Hands over the matches of a list as they are read.
struct Each<'a>(&'a mut dyn FnMut(Played));

impl<'de> Visitor<'de> for Each<'_> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a list of matches")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut all: A) -> Result<(), A::Error> {
        while let Some(one) = all.next_element()? {
            (self.0)(one);
        }
        Ok(())
    }
}

/// `count` of the matches of a file, or all of them, and how many there are. Every match is as
/// likely to be taken as any other, and the same seed takes the same ones, in the file's order.
pub fn sample(
    path: &Path,
    count: Option<usize>,
    seed: u64,
) -> Result<(Vec<Played>, usize), String> {
    let told = |e: String| format!("{}: {e}", path.display());
    let file = File::open(path).map_err(|e| told(e.to_string()))?;
    let (mut taken, mut seen) = (Vec::<(usize, Played)>::new(), 0);
    let mut draw = Draw::new(seed);
    let mut take = |one: Played| {
        let most = count.unwrap_or(usize::MAX);
        if taken.len() < most {
            taken.push((seen, one));
        } else {
            // The n-th match takes the place of another `count` times in n.
            let place = draw.below(seen + 1);
            if let Some(old) = taken.get_mut(place) {
                *old = (seen, one);
            }
        }
        seen += 1;
    };
    let mut reader = serde_json::Deserializer::from_reader(BufReader::new(file));
    let read = reader.deserialize_seq(Each(&mut take));
    read.map_err(|e| told(e.to_string()))?;
    taken.sort_by_key(|(at, _)| *at);
    Ok((taken.into_iter().map(|(_, one)| one).collect(), seen))
}
