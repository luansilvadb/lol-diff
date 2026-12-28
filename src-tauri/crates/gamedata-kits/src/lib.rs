//! Turns the game's record of a champion into its combat sheet (`gamedata::kit`): what each
//! ability does in numbers, read from the game's own files so that it follows every patch. No
//! network and no files: the caller hands over the JSON it has.

mod complement;
mod coverage;
mod error;
mod formula;
mod game;
pub mod node;
mod promises;
mod readable;
mod review;
mod sheet;
mod strings;
mod text;

use gamedata::kit::{Kit, Slot};
use serde_json::Value as Json;

pub use coverage::{coverage, Coverage};
pub use error::KitError;
pub use promises::{promises, said, Promise, Said};
pub use readable::readable;
pub use sheet::at_the_nearest;
pub use strings::Strings;

/// The sheet of one champion. `alias` is the folder name of its file ("monkeyking"), `file` the
/// parsed `<alias>.bin.json` and `strings` the English string table.
pub fn read_champion(alias: &str, file: &Json, strings: &Strings) -> Result<Kit, KitError> {
    let records = game::Records::read(alias, file).ok_or_else(|| KitError::NoRecord(alias.to_string()))?;
    let missing = |what| KitError::Missing { champion: alias.to_string(), what };
    let passive = records.passive().ok_or_else(|| missing("the passive"))?;
    let slots = records.slots();
    if slots.len() != 4 {
        return Err(missing("one of Q, W, E and R"));
    }
    let mut abilities = vec![sheet::ability(&records, strings, passive, Slot::P, None)];
    let keys = [Slot::Q, Slot::W, Slot::E, Slot::R];
    abilities
        .extend(keys.into_iter().zip(slots).map(|(slot, spell)| sheet::ability(&records, strings, spell, slot, None)));
    sheet::quotes::drop_counted(&mut abilities);
    let (forms, mut unplaced) = sheet::forms::forms(&records);
    abilities.extend(forms.into_iter().map(|f| sheet::ability(&records, strings, f.spell, f.slot, Some(f.name))));
    for (slot, name) in complement::forms(alias) {
        unplaced.retain(|found| *found != name);
        if let Some(spell) = records.named(name) {
            abilities.push(sheet::ability(&records, strings, spell, slot, Some(name.to_string())));
        }
    }
    let mut notes = Vec::new();
    let mut mechanics = complement::apply(records, &mut abilities, &mut notes);
    sheet::lone::split(&records, strings, &mut abilities, &mut mechanics);
    sheet::state::read(&records, strings, &abilities, &mut mechanics);
    sheet::unmarked::read(&records, strings, &mut abilities, &mut mechanics);
    sheet::restores(&records, strings, &mut abilities, &mut mechanics);
    // A complement that speaks of the passive has already said when it procs.
    let spoken = complement::speaks_of_passive(alias);
    if let Some(wait) = sheet::passive_cooldown(&records, strings, passive).filter(|_| !spoken) {
        sheet::limit_passive(&mut abilities, &mut mechanics, wait);
    }
    sheet::ceiling::count(&mut abilities);
    sheet::settle(&records, &mut abilities, &mechanics);
    let mut review = review::of(&abilities, &mechanics);
    review.extend(notes);
    review.extend(unplaced.into_iter().map(|name| format!("ability {name} belongs to no key")));
    let mut attack = sheet::attack::attack(&records);
    if let Err(why) = complement::attack(records, &mut abilities, &mut attack) {
        review.push(format!("complement: {why}"));
    }
    sheet::by_rank::count(&records, &mut abilities);
    review.extend(review::absurd(&records, &abilities, &mechanics, &attack));
    Ok(Kit { champion: alias.to_string(), attack, abilities, mechanics, review })
}
