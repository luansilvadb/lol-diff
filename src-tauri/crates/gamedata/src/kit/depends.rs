//! What a part of an ability needs besides landing. The sheet says of what kind it is; how often
//! that happens is for whoever fights with the sheet to say, once for each kind.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Circumstance {
    /// Terrain where the enemy happens to stand.
    Wall,
    /// Terrain the champion brings along, or steers towards.
    ChosenWall,
    /// The best part of the area: its middle, its edge, its tip.
    Spot,
    /// The best distance there is: what changes with it goes this much of the way from the ordinary
    /// to the best.
    Far,
    /// Another key of the champion on the same enemy just before.
    Combo,
    /// A state the champion fights its way into: a bar that is full, or in its best part.
    Stance,
    /// A champion hurting this one meanwhile.
    Struck,
    /// Coming from out of sight.
    Unseen,
    /// The enemy turning its back.
    Behind,
    /// Another enemy, of whatever kind, in the right place beside the first.
    Another,
    /// Terrain or another enemy, whichever is there.
    WallOrAnother,
    /// The target, enemy or friend, with little health left.
    Low,
    /// The part of the enemy's armor that is not its own: what only counts on that.
    BonusArmor,
    /// So many of the versions the ability comes in have it.
    Among { have: u8, of: u8 },
}

/// `Depends::what` of the resistances a key cuts.
pub const SHRED: &str = "Shred";

/// One thing of an ability that is only there sometimes. Named twice, it needs both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Depends {
    /// `Hit::source`, or the name of the control, of the state or of the stat raised.
    pub what: String,
    pub on: Circumstance,
    /// There when that does not happen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unless: bool,
}
