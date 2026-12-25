//! The client's champion files (champions/<key>.json) and its list of them.

use serde::Deserialize;

/// One entry of champion-summary.json, which also lists things that are not champions.
#[derive(Deserialize)]
pub struct Summary {
    pub id: i64,
    pub alias: String,
}

/// One champion in one language of the client.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientChampion {
    pub name: String,
    pub title: String,
    pub short_bio: String,
    pub tactical_info: TacticalInfo,
    pub playstyle_info: PlaystyleInfo,
    pub roles: Vec<String>,
    pub passive: ClientPassive,
    pub spells: Vec<ClientSpell>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientPassive {
    pub name: String,
    pub description: String,
    pub ability_icon_path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientSpell {
    pub name: String,
    pub description: String,
    /// The long tooltip, with placeholders for its numbers.
    #[serde(default)]
    pub dynamic_description: String,
    pub cost: String,
    /// One per rank, followed by padding ranks.
    pub cooldown_coefficients: Vec<f64>,
    pub cost_coefficients: Vec<f64>,
    pub range: Vec<f64>,
    pub ability_icon_path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TacticalInfo {
    pub damage_type: GameDamage,
    pub attack_type: AttackType,
    pub difficulty: f64,
}

/// The damage a champion deals, as the game names it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(from = "String")]
pub enum GameDamage {
    Magic,
    Physical,
    Mixed,
    /// A name this code does not know.
    Other(String),
}

impl From<String> for GameDamage {
    fn from(name: String) -> Self {
        match name.as_str() {
            "kMagic" => Self::Magic,
            "kPhysical" => Self::Physical,
            "kMixed" => Self::Mixed,
            _ => Self::Other(name),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttackType {
    Melee,
    Ranged,
}

/// Scores from 0 to 3.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaystyleInfo {
    pub damage: f64,
    pub durability: f64,
    pub crowd_control: f64,
    pub mobility: f64,
    pub utility: f64,
}
