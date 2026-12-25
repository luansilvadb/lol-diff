use gamedata::kit::BoostStat::{AbilityPower, Armor, AttackDamage, AttackSpeed, Health, MagicResist};
use gamedata::kit::Slot::R;

use super::super::super::piece::{Num, Piece};

// Everything core is stolen for as long as the duel in the Death Realm lasts.
pub const PIECES: &[Piece] = &[Piece::Steal {
    slot: R,
    stats: &[AbilityPower, AttackDamage, AttackSpeed, Armor, MagicResist, Health],
    share: Num::Of("R", "StatStealPercentScalar*100"),
    seconds: Some(Num::Of("R", "SpiritRealmDuration")),
}];
