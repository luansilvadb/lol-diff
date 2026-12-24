//! What the game's files say: how often each champion is picked in each position, and each
//! champion's profile.

use std::collections::{HashMap, HashSet};

use gamedata::OrderedMap;

use super::cdragon::{champion_listing_url, champion_url, champions_folder, statistics_url, Listed};
use super::statistics::position_rates;
use super::{json, lenient, parse, DdChampion, GameChampion, GameDamage};
use crate::source::{get_all, Source};
use crate::{Error, Result};

/// Champion files asked for at a time.
const AT_ONCE: usize = 8;

/// The champions that have a file, by id and in Data Dragon's order.
pub(super) type WithFile<'a> = Vec<(&'a String, &'a DdChampion)>;

// Champions that may lack a file before the folder reads as still being filled: one in twenty,
// and always the one released today.
fn allowed_absent(champions: usize) -> usize {
    (champions / 20).max(1)
}

pub(super) fn listed<'a>(
    source: &dyn Source,
    version: &str,
    champions: &'a OrderedMap<DdChampion>,
    warnings: &mut Vec<String>,
) -> Result<WithFile<'a>> {
    let url = champion_listing_url(version)?;
    let names: HashSet<String> = json::<Vec<Listed>>(source, &url)?.into_iter().map(|file| file.name).collect();
    let (listed, absent): (Vec<_>, Vec<_>) =
        champions.iter().partition(|(_, champion)| names.contains(&format!("{}.json", champion.key)));
    if absent.len() > allowed_absent(champions.len()) {
        let such = absent.first().map_or("", |(id, _)| id.as_str());
        let reason = format!("{} of {} champions have no file yet, such as {such}", absent.len(), champions.len());
        return Err(Error::Source { url, reason });
    }
    let without = |(id, champion): (&String, &DdChampion)| {
        format!("CommunityDragon has no champion file for {id} ({})", champion.key)
    };
    warnings.extend(absent.into_iter().map(without));
    Ok(listed)
}

pub(super) fn rates(
    source: &dyn Source,
    version: &str,
    champions: &OrderedMap<DdChampion>,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, OrderedMap<f64>>> {
    let url = statistics_url(version)?;
    let script = source.get(&url)?;
    let rates = position_rates(&String::from_utf8_lossy(&script)).map_err(|reason| Error::Shape { url, reason })?;
    for (id, champion) in champions.iter().filter(|(_, champion)| !rates.contains_key(&champion.key)) {
        warnings.push(format!("CommunityDragon champion statistics list no position for {id} ({})", champion.key));
    }
    Ok(rates)
}

pub(super) fn champions(
    source: &dyn Source,
    version: &str,
    listed: &WithFile,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, GameChampion>> {
    let urls = listed.iter().map(|(_, champion)| champion_url(version, &champion.key)).collect::<Result<Vec<_>>>()?;
    let answers = get_all(source, &urls, AT_ONCE)?;
    let parsed = listed.iter().zip(answers).map(|((id, _), bytes)| ((*id).clone(), parse::<GameChampion>(&bytes)));
    let label = "CommunityDragon champion files";
    let read = lenient::keep_readable(label, &champions_folder(version)?, parsed, warnings)?;
    for (id, _) in listed {
        if let Some(GameDamage::Other(name)) = read.get(*id).map(|champion| &champion.tactical_info.damage_type) {
            warnings.push(format!("{label}: {id} has the damage type \"{name}\", which is not known"));
        }
    }
    Ok(read)
}
