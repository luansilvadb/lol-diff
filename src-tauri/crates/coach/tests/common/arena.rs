//! A small world where the test knows who should come out ahead: a few champions of each lane, and
//! copies of one of them.

use std::collections::BTreeMap;

use coach::{Build, Typical};
use fighters::Sheets;
use gamedata::{kit_key, Champion};

use super::{kits, played, World, LANES};

/// The champion copied, and where: its copies are `Twin`, the very same, and `Giant`, with more of
/// every number it starts with.
pub const ORIGINAL: &str = "Garen";
const OF_A_LANE: usize = 10;

pub struct Small {
    pub sheets: Sheets,
    pub typical: Typical,
}

fn copy(original: &Champion, id: &str, times: f64) -> Champion {
    let mut copy = original.clone();
    copy.id = id.to_string();
    for (name, value) in copy.stats.iter_mut() {
        if ["hp", "attackdamage", "armor", "spellblock"].contains(&name.as_str()) {
            *value *= times;
        }
    }
    copy
}

/// How often everybody is picked is told by `rate`: nothing may come of it.
pub fn small(world: &World, rate: impl Fn(usize) -> f64) -> Small {
    let original = world.champions.iter().find(|one| one.id == ORIGINAL);
    let original = original.expect("a champion of the game");
    let mut champions = world.champions.clone();
    champions.extend([copy(original, "Twin", 1.0), copy(original, "Giant", 1.4)]);
    let mut sheets = kits().expect("the sheets the world was made of");
    let kit = sheets[&kit_key(ORIGINAL)].clone();
    for id in ["Twin", "Giant"] {
        sheets.insert(kit_key(id), kit.clone());
    }
    let mut builds: BTreeMap<String, BTreeMap<String, Build>> = BTreeMap::new();
    for (_, lane) in LANES {
        let all = played(world, lane, |one| one.id != ORIGINAL);
        let mut all: Vec<String> = all.into_iter().take(OF_A_LANE).collect();
        if lane == "TOP" {
            all.extend([ORIGINAL, "Twin", "Giant"].map(str::to_string));
        }
        for id in all {
            let lanes = builds.entry(id).or_default();
            lanes.insert(lane.to_string(), Build::default());
        }
    }
    for (at, champion) in champions.iter_mut().enumerate() {
        for (_, much) in champion
            .position_rates
            .iter_mut()
            .flat_map(|all| all.iter_mut())
        {
            *much *= rate(at);
        }
    }
    Small {
        sheets: Sheets::new(&champions, sheets, world.gear.clone()),
        typical: Typical {
            patch: "16.1".to_string(),
            builds,
            ..Typical::default()
        },
    }
}
