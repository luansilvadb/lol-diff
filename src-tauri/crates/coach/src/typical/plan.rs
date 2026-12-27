//! What one champion of the table buys and brings, given what the table says of the others.

use super::measured::Entry;
use super::perks::{bring, loadout, Bring};
use super::simple::Trial;
use super::Build;
use crate::advise::{question, Question};
use crate::book::Book;
use crate::judge::How;
use crate::known::{Match, Seat, MAGICAL_FOOTWEAR};
use crate::perks::{Loadout, Trees};
use crate::skills::finished_first;
use crate::tested::Allowed;

/// Line-ups each build is weighed against: two hundred builds, several times over, and none of
/// them has to be exact.
const FEWER: usize = 3;
/// What starting differently means: any of this many first purchases.
const START: usize = 3;

/// What a champion bought and brought in the round before stands until something is better by more
/// than this share of what it gives. Many builds are worth the same within a few parts in a
/// hundred, and which of them comes first turns with every small thing the others change: without
/// this, nine in ten builds go on changing for ever. Neither of two equals is favoured, only the
/// one there was.
pub(super) const NOISE: f64 = 0.04;

/// A match nobody knows anything of.
fn nobody(entry: &Entry) -> Match {
    Match {
        me: Seat::at(&entry.champion, entry.lane),
        ..Match::default()
    }
}

/// The question of what a champion buys there, with the page it usually brings.
pub(super) fn unknown<'a>(book: &'a Book<'a>, entry: &Entry, how: &How) -> Option<Question<'a>> {
    question(book, &nobody(entry), how.clone(), FEWER)
}

/// The same with this page, finishing the ability `first` before the others.
pub(super) fn styled<'a>(
    book: &'a Book<'a>,
    entry: &Entry,
    how: &How,
    page: &Loadout,
    first: Option<usize>,
) -> Option<Question<'a>> {
    let known = nobody(entry);
    let mut asked = unknown(book, entry, how)?.bringing(book, &known, page);
    let allowed = Allowed::to(book, &entry.champion, entry.lane);
    asked.allow(&known, allowed.choosing(page.keystone(), first));
    Some(asked)
}

fn start(build: &Build) -> &[u32] {
    build.order.get(..START).unwrap_or(&build.order)
}

/// Whether two builds begin with other items, or bring something else to them.
pub(super) fn differ(a: &Build, b: &Build) -> bool {
    start(a) != start(b)
        || (&a.runes, &a.shards, &a.spells) != (&b.runes, &b.shards, &b.spells)
        || a.skills != b.skills
}

/// Whether it begins with boots that its own runes keep the game from selling by then.
pub(super) fn too_soon(book: &Book, build: &Build) -> bool {
    let boots = build
        .order
        .first()
        .is_some_and(|&id| book.catalog.is_boots(id));
    boots && build.runes.contains(&MAGICAL_FOOTWEAR)
}

/// The items alone, against others who hold none.
pub(super) fn bare(book: &Book, entry: &Entry, how: &How) -> Build {
    let Some(asked) = unknown(book, entry, how) else {
        return Build::default();
    };
    Build {
        start: asked.start.into_iter().collect(),
        order: Trial::new(&asked).order(),
        ..Build::default()
    }
}

/// One champion's build, given what everyone bought in the round before.
pub(super) fn plan(book: &Book, entry: &Entry, how: &How) -> Build {
    let Some(asked) = unknown(book, entry, how) else {
        return Build::default();
    };
    let trial = Trial::new(&asked);
    let mut build = Build {
        start: asked.start.into_iter().collect(),
        order: trial.order(),
        ..Build::default()
    };
    // What was bought against nobody's items is nothing to hold on to.
    let before = book.typical.build(&entry.champion, entry.lane);
    let before = before.filter(|before| !before.runes.is_empty());
    if let Some(before) = before {
        if trial.better(&build.order, &before.order) <= NOISE {
            build.order.clone_from(&before.order);
        }
    }
    let allowed = Allowed::to(book, &entry.champion, entry.lane);
    let buys = |page: &Loadout, first: Option<usize>| {
        let asked = styled(book, entry, how, page, first);
        asked.map_or_else(Vec::new, |asked| Trial::new(&asked).order())
    };
    let wanted = Bring {
        trees: &Trees::new(book.sheets, &allowed),
        suits: &|keystone, order| allowed.clone().choosing(keystone, None).suits(order),
        buys: &|page| buys(page, None),
        before,
        // With other items any other page may be the one.
        anew: before.is_none_or(|before| start(before) != start(&build)),
        noise: NOISE,
    };
    bring(asked.judge, &asked.request.situation, &wanted, &mut build);
    // The items had no say in an ability that nobody finishes first with all of them.
    let first = finished_first(&build.skills);
    let page = loadout(&build);
    if !allowed.choosing(page.keystone(), first).suits(&build.order) {
        build.order = buys(&page, first);
    }
    if too_soon(book, &build) && build.order.len() > 1 {
        build.order.swap(0, 1);
    }
    build
}
