//! Grievous Wounds, whichever damage applies them.

use gamedata::gear::{On, Trigger};

use crate::make::*;

pub fn grievous_wounds(r: &Reader, out: &mut Out) -> Read<()> {
    let trigger = if r.text.contains("<magicDamage>") {
        Trigger::MagicDamage
    } else if r.text.contains("physical damage") {
        Trigger::PhysicalDamage
    } else {
        return Err("the text no longer says which damage applies the wounds".to_string());
    };
    let cut = grievous(r.v("GrievousAmount")?, r.v("GrievousDuration")?);
    out.piece(r.name, trigger, On::Target, vec![cut]);
    Ok(())
}
