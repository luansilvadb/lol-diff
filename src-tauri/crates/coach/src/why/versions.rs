//! What I am with an item, without it, and with only some of what it does.

use combat::{Ability, Fighter};
use fighters::Origins;

use super::look::Look;
use crate::judge::{Fight, MatchJudge};

/// The first three versions every item has; one for each effect taken out comes after them.
pub(super) const BARE: usize = 0;
pub(super) const WHOLE: usize = 1;
pub(super) const NUMBERS: usize = 2;
pub(super) const EFFECTS: usize = 3;

/// A version of me, alone and in company: what only helps company is not there for one alone.
pub(super) struct Me {
    alone: Option<Fighter>,
    joined: Option<Fighter>,
}

impl Me {
    /// Whichever of the two is in `fight`.
    pub fn at(&self, fight: &Fight) -> Option<&Fighter> {
        let me = if fight.alone() {
            &self.alone
        } else {
            &self.joined
        };
        me.as_ref()
    }
}

/// `fighter` without what comes from any of `names`. Abilities are blanked and not removed: the
/// rest of the fighter knows them by their place in the list.
fn stripped((fighter, origins): &(Fighter, Origins), names: &[&str]) -> Fighter {
    let gone = |from: Option<&String>| from.is_some_and(|name| names.contains(&name.as_str()));
    let mut out = fighter.clone();
    for (at, ability) in out.abilities.iter_mut().enumerate() {
        if gone(origins.abilities.get(at)) {
            *ability = Ability::default();
        }
    }
    let mut from = origins.effects.iter();
    out.effects.retain(|_| !gone(from.next()));
    out
}

/// The effects of the item that made it into the fighter. A piece that only raises numbers leaves
/// nothing there to take out, and counts with the numbers.
fn effects_of<'b>(
    judge: &MatchJudge<'b>,
    id: u32,
    me: [&Option<(Fighter, Origins)>; 2],
) -> Vec<&'b str> {
    let mut names: Vec<&str> = Vec::new();
    let sheet = judge.book.items.iter().find(|sheet| sheet.id == id);
    for piece in sheet.iter().flat_map(|sheet| &sheet.pieces) {
        let origins = me.into_iter().flatten().map(|(_, origins)| origins);
        let mut from = origins.flat_map(|o| o.effects.iter().chain(&o.abilities));
        if !names.contains(&piece.name.as_str()) && from.any(|name| *name == piece.name) {
            names.push(&piece.name);
        }
    }
    names
}

/// The effects of the item looked at, and every version of me there is to compare.
pub(super) fn versions<'b>(judge: &MatchJudge<'b>, look: &Look<'b>) -> (Vec<&'b str>, Vec<Me>) {
    let (alone, joined) = (look.stage.alone.as_ref(), look.stage.joined.as_ref());
    let whole = [alone, joined].map(|body| Some(body?.explained(&look.held)));
    let [whole_alone, whole_joined] = &whole;
    let names = effects_of(judge, look.id, [whole_alone, whole_joined]);
    let less = |names: &[&str]| Me {
        alone: whole_alone.as_ref().map(|me| stripped(me, names)),
        joined: whole_joined.as_ref().map(|me| stripped(me, names)),
    };
    let bare = Me {
        alone: alone.map(|body| body.judged(&look.without)),
        joined: joined.map(|body| body.judged(&look.without)),
    };
    let mut versions = vec![bare, less(&[]), less(&names)];
    versions.extend(names.iter().map(|&name| less(&[name])));
    (names, versions)
}
