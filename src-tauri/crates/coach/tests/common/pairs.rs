//! Tables of pairs written by hand, where only what a test is about changes anything.

use coach::draft::{Draft, DraftTable, Note, Pick, Scenes, Taken};
use coach::Lane;
use serde_json::json;

pub const LANES: [&str; 5] = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];

/// Two of each lane, `<lane>1` and `<lane>2`, as often played and all the same, and whoever a test
/// adds.
pub struct Hand {
    picks: Vec<Pick>,
    base: Vec<Scenes>,
    /// Ally, me, the other one, seconds.
    changes: Vec<(bool, String, String, Scenes)>,
}

impl Hand {
    pub fn new() -> Hand {
        let mut out = Hand {
            picks: Vec::new(),
            base: Vec::new(),
            changes: Vec::new(),
        };
        for lane in LANES {
            for name in ["1", "2"] {
                out = out.with(&format!("{lane}{name}"), lane, [0.0; 3]);
            }
        }
        out
    }

    /// Another champion, with what it brings among usual people.
    pub fn with(mut self, champion: &str, lane: &str, base: Scenes) -> Hand {
        self.picks.push(Pick {
            champion: champion.into(),
            lane: lane.into(),
            rate: 10.0,
        });
        self.base.push(base);
        self
    }

    pub fn against(mut self, me: &str, enemy: &str, seconds: Scenes) -> Hand {
        self.changes.push((false, me.into(), enemy.into(), seconds));
        self
    }

    pub fn beside(mut self, me: &str, ally: &str, seconds: Scenes) -> Hand {
        self.changes.push((true, me.into(), ally.into(), seconds));
        self
    }

    pub fn table(&self) -> DraftTable {
        let whole = |seconds: &Scenes| seconds.map(|one| (one * 100.0).round() as i32);
        let at = |champion: &str| {
            let found = self.picks.iter().position(|pick| pick.champion == champion);
            found.unwrap_or_else(|| panic!("no {champion}"))
        };
        let count = self.picks.len();
        let rows = |side: bool| {
            let mut rows = vec![vec![0; 3 * count]; count];
            for (_, me, other, seconds) in self.changes.iter().filter(|one| one.0 == side) {
                let from = 3 * at(other);
                rows[at(me)][from..from + 3].copy_from_slice(&whole(seconds));
            }
            rows
        };
        let table = json!({
            "patch": "16.1",
            "picks": self.picks,
            "base": self.base.iter().map(whole).collect::<Vec<_>>(),
            "against": rows(false),
            "beside": rows(true),
        });
        serde_json::from_value(table).expect("a table of pairs")
    }
}

pub fn taken(champion: &str, lane: Lane) -> Taken {
    Taken {
        champion: champion.into(),
        lane: Some(lane),
    }
}

/// A draft of the middle lane.
pub fn middle(allies: &[(&str, Lane)], enemies: &[(&str, Lane)]) -> Draft {
    let team = |all: &[(&str, Lane)]| all.iter().map(|(id, lane)| taken(id, *lane)).collect();
    Draft {
        lane: Lane::Middle,
        allies: team(allies),
        enemies: team(enemies),
        banned: Vec::new(),
    }
}

pub fn five(names: [&'static str; 5]) -> Vec<(&'static str, Lane)> {
    let lanes = [
        Lane::Top,
        Lane::Jungle,
        Lane::Middle,
        Lane::Bottom,
        Lane::Support,
    ];
    names.into_iter().zip(lanes).collect()
}

pub fn note(table: &DraftTable, draft: &Draft, champion: &str) -> Note {
    let found = table.note(draft, champion);
    found.unwrap_or_else(|| panic!("no note of {champion}"))
}
