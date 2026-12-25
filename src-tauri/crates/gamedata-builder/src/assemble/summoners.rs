//! The summoner spells of Summoner's Rift.

use gamedata::SummonerSpell;

use crate::model::{ClientSummoner, StringTable};
use crate::{js, Error, Result};

const RIFT_MODE: &str = "CLASSIC";

/// The app knows a spell by the game's name for it ("SummonerDot" for Ignite), which the client's
/// list lacks: it is the one of `names` whose English text is the spell's name.
pub fn summoners(all: &[ClientSummoner], names: &[String], english: &StringTable) -> Result<Vec<SummonerSpell>> {
    let mut spells = Vec::new();
    for spell in all.iter().filter(|spell| spell.game_modes.iter().any(|mode| mode == RIFT_MODE)) {
        let named = |key: &&String| english.get(&format!("spell_{key}_name")) == Some(spell.name.as_str());
        let key = names.iter().find(named);
        let key = key.ok_or_else(|| Error::Data(format!("the game has no summoner spell named {}", spell.name)))?;
        spells.push(SummonerSpell {
            id: spell.id,
            key: key.clone(),
            name_en: spell.name.clone(),
            cooldown: js::number_to_string(spell.cooldown),
            icon: format!("img/summoner/{key}.png"),
        });
    }
    if spells.is_empty() {
        return Err(Error::Data("the client lists no summoner spell of the classic mode".into()));
    }
    spells.sort_by(|a, b| js::utf16_order(&a.key, &b.key));
    Ok(spells)
}
