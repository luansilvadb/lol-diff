//! The groups the figures are told by.

use fighters::Sheets;
use serde::Serialize;

/// What a champion is, by the first tag of its sheet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Class {
    Marksman,
    Mage,
    Assassin,
    #[default]
    Fighter,
    Tank,
    Support,
}

impl Class {
    pub const ALL: [Class; 6] = [
        Class::Marksman,
        Class::Mage,
        Class::Assassin,
        Class::Fighter,
        Class::Tank,
        Class::Support,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Class::Marksman => "marksmen",
            Class::Mage => "mages",
            Class::Assassin => "assassins",
            Class::Fighter => "fighters",
            Class::Tank => "tanks",
            Class::Support => "supports",
        }
    }

    pub fn of(sheets: &Sheets, champion: &str) -> Class {
        let sheet = sheets.champions().find(|sheet| sheet.id == champion);
        match sheet
            .and_then(|sheet| sheet.tags.first())
            .map(String::as_str)
        {
            Some("Marksman") => Class::Marksman,
            Some("Mage") => Class::Mage,
            Some("Assassin") => Class::Assassin,
            Some("Tank") => Class::Tank,
            Some("Support") => Class::Support,
            _ => Class::Fighter,
        }
    }

    /// Those who are there to deal damage from the back or to one enemy.
    pub fn carries(self) -> bool {
        matches!(self, Class::Marksman | Class::Mage | Class::Assassin)
    }
}

/// How the match stands for a side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Situation {
    Behind,
    Even,
    Ahead,
    /// So far apart that what anybody holds hardly matters.
    Over,
}

/// Thousands of gold between two teams that are still even, and past which it is as good as over.
const EVEN: f64 = 2.0;
const OVER: f64 = 8.0;

impl Situation {
    pub const ALL: [Situation; 3] = [Situation::Even, Situation::Behind, Situation::Ahead];

    /// `lead` is in thousands of gold.
    pub fn of(lead: f64) -> Situation {
        match lead {
            lead if lead.abs() < EVEN => Situation::Even,
            lead if lead.abs() >= OVER => Situation::Over,
            lead if lead < 0.0 => Situation::Behind,
            _ => Situation::Ahead,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Situation::Behind => "2 to 8 thousand behind",
            Situation::Even => "even, up to 2 thousand",
            Situation::Ahead => "2 to 8 thousand ahead",
            Situation::Over => "8 thousand apart or more",
        }
    }
}
