//! Any two champions of a draft: what they do for each other on one side, and to each other on
//! opposite ones. The tables come from matches (`gamedata::Crosses`); here they are only read.

use std::array::from_fn;

use gamedata::{Champion, Crosses, DamageType, Kind, KINDS};

/// A champion in its lane, as the tables see it.
pub(crate) struct Stand<'a> {
    table: &'a Crosses,
    kind: Kind,
    own: [Kind; 2],
}

fn kind(champion: &Champion) -> Kind {
    let tag = |name: &str| match champion.tags.iter().position(|tag| tag == name) {
        Some(0) => 1.0,
        Some(_) => 0.5,
        None => 0.0,
    };
    let rating = |name: &str| champion.ratings.get(name).copied().unwrap_or(0.0);
    let magic = if champion.damage_type == DamageType::Ap { 1.0 } else { 0.0 };
    let heal = champion.traits.get("heal").copied().unwrap_or(0.0);
    [magic, tag("Mage"), tag("Assassin"), tag("Support"), rating("toughness"), rating("control"), rating("mobility"), heal]
}

fn times(a: &Kind, b: &Kind) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn through(a: &Kind, table: &[Kind; KINDS], b: &Kind) -> f64 {
    a.iter().zip(table).map(|(a, row)| a * times(row, b)).sum()
}

impl<'a> Stand<'a> {
    /// In the lane given, or in the one it is played in most. None without a table for it.
    pub fn of(table: &'a Crosses, champion: &Champion, lane: Option<&str>) -> Option<Self> {
        let usual = table.usual.get(lane.or(champion.positions.first().map(String::as_str))?)?;
        let all = kind(champion);
        Some(Stand { table, kind: from_fn(|i| all[i] - usual[i]), own: table.own.get(&champion.id).copied().unwrap_or_default() })
    }

    /// Wins in 100 this one gains by having the other as an enemy; the other loses as many.
    pub fn against(&self, other: &Stand) -> f64 {
        through(&self.kind, &self.table.against, &other.kind) + times(&self.own[0], &other.kind) - times(&other.own[0], &self.kind)
    }

    /// Wins in 100 both gain by being on the same side.
    pub fn beside(&self, other: &Stand) -> f64 {
        through(&self.kind, &self.table.beside, &other.kind) + times(&self.own[1], &other.kind) + times(&other.own[1], &self.kind)
    }
}
