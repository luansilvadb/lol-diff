//! What an area does to all but the enemy it is fought against goes on to those beside that one.

use gamedata::kit::{Ability, Control, Mechanic, Slot, Target, Trigger};

use crate::game::Records;
use crate::strings::Strings;
use crate::text;

/// Holds back on the key the controls only the others get, and hands them on to them.
pub fn read(records: &Records, strings: &Strings, abilities: &mut [Ability], mechanics: &mut Vec<Mechanic>) {
    let around = |a: &&mut Ability| a.form.is_none() && a.slot != Slot::P && a.target == Target::Area;
    for ability in abilities.iter_mut().filter(around) {
        let Some(spell) = records.named(&ability.spell) else { continue };
        let kinds = text::to_the_unmarked(&text::tokenize(&super::tooltip(strings, spell).0));
        let mut others: Vec<Control> = Vec::new();
        for control in ability.controls.iter_mut().filter(|control| kinds.contains(&control.kind)) {
            others.push(Control { conditional: false, ..control.clone() });
            control.conditional = true;
        }
        if !others.is_empty() {
            let on = vec![Trigger::Hit(ability.slot)];
            let (over, hits) = (ability.target, Vec::new());
            let spread = Mechanic::Spreads { on, every: 1, cooldown: None, over, from: None, hits, controls: others };
            mechanics.push(spread);
        }
    }
}
