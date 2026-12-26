//! What stands at the right of a "?" card: the stats and the effects of an item, or the items of a
//! build, each with its share of what they give.

use advisor::paired;
use coach::Why;

use super::book::Book;
use crate::screens::WhyPart;

pub(super) fn total(all: &[Why]) -> f64 {
    all.iter().map(|why| why.gain).sum()
}

/// By kind of fight.
pub(super) fn summed(all: impl Iterator<Item = [f64; 3]>) -> [f64; 3] {
    all.fold([0.0; 3], |sum, one| paired(sum, one, |sum, one| sum + one))
}

pub(super) fn shares(gain: f64) -> impl Fn(f64) -> f64 {
    move |value| if gain > 0.0 { (value / gain).clamp(0.0, 1.0) } else { 0.0 }
}

pub(super) fn items_of(build: &[u32], all: &[Why]) -> Vec<WhyPart> {
    let share = shares(total(all));
    let item = |&id: &u32| {
        let why = all.iter().find(|why| why.item == id);
        let (gain, scenes) = why.map(|why| (why.gain, why.scenes)).unwrap_or_default();
        WhyPart { item: Some(id), effect: None, place: None, weight: share(gain), fights: scenes.map(&share) }
    };
    build.iter().map(item).collect()
}

/// `why`: what is known of the item, nothing yet when None.
pub(super) fn effects_of(book: &Book, item: u32, why: Option<&Why>) -> Vec<WhyPart> {
    let share = shares(why.map_or(0.0, |why| why.gain));
    let part = |effect: Option<&str>, fights: Option<[f64; 3]>| {
        let fights = fights.unwrap_or_default();
        WhyPart {
            item: None,
            effect: effect.map(str::to_string),
            place: effect.and_then(|name| book.place_of(item, name)),
            weight: share(fights.iter().sum()),
            fights: fights.map(&share),
        }
    };
    let sheet = book.sheets.items().find(|sheet| sheet.id == item);
    let mut names: Vec<&str> = Vec::new();
    for piece in sheet.iter().flat_map(|sheet| &sheet.pieces) {
        if !names.contains(&piece.name.as_str()) {
            names.push(&piece.name);
        }
    }
    let lost = |name: &str| why?.by_scene.effects.iter().find(|(effect, _)| effect == name).map(|(_, lost)| *lost);
    let effects = names.into_iter().map(|name| part(Some(name), lost(name)));
    std::iter::once(part(None, why.map(|why| why.by_scene.stats))).chain(effects).collect()
}
