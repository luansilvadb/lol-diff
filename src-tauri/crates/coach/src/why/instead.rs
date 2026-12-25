//! What would take the place of an item.

use std::sync::atomic::AtomicUsize;

use advisor::{worth_of, Held, HeldItem, Kind, SECONDS_PER_SPEED};

use crate::judge::{counted, Fight, MatchJudge, Stage};
use crate::parallel;
use crate::typical::holding;

/// Others weighed in every fight, after a look at all of them in the one that counts most.
const TRIED: usize = 10;

/// Where the items are compared: what I have without the one asked about, and how often each scene
/// comes up at that minute.
pub(super) struct Place<'a> {
    pub held: &'a Held,
    pub weights: [f64; 3],
    pub minute: f64,
}

/// What could be bought instead of `item`: boots for boots, and nothing that cannot be held with
/// the others.
fn others(judge: &MatchJudge, order: &[u32], item: u32, held: &Held) -> Vec<u32> {
    let catalog = &judge.book.catalog;
    let Some(kind) = catalog.get(item).map(|item| item.kind) else {
        return Vec::new();
    };
    let whole = |id: &u32| {
        let kind = catalog.get(*id).map(|item| item.kind);
        !matches!(
            kind,
            None | Some(Kind::Component | Kind::BasicBoots | Kind::Extra)
        )
    };
    let kept: Vec<u32> = held
        .items()
        .iter()
        .map(|item| item.id)
        .filter(whole)
        .collect();
    let fits = |id: u32| {
        let with = [kept.as_slice(), &[id]].concat();
        !order.contains(&id) && !held.has(id) && catalog.legal(&with)
    };
    let same = catalog.iter().filter(|other| other.kind == kind);
    let mine = same.filter(|other| !other.ranged_only || judge.me.player.ranged);
    mine.map(|other| other.id).filter(|&id| fits(id)).collect()
}

/// What holding `held` brings in `fights`, each with what it counts for.
fn worth(
    judge: &MatchJudge,
    stage: &Stage,
    fights: &[(f64, &Fight)],
    held: &Held,
    refused: &AtomicUsize,
) -> f64 {
    let ready = |alone: bool| {
        let body = if alone { &stage.alone } else { &stage.joined };
        let any = fights.iter().any(|(_, fight)| fight.alone() == alone);
        body.as_ref().filter(|_| any).map(|body| body.with(held))
    };
    let (alone, joined) = (ready(true), ready(false));
    let margins = fights.iter().filter_map(|(weight, fight)| {
        let me = if fight.alone() { &alone } else { &joined };
        Some(weight * fight.margin(me.as_ref()?, judge.simulator(), refused))
    });
    margins.sum()
}

/// The best item to have where `item` is, how far behind it is, and the fights it took. `gain` is
/// what `item` gives. The gold one costs more than the other counts as what gold usually brings,
/// so that a dear item is not ahead for being dear.
pub(super) fn second(
    judge: &MatchJudge,
    order: &[u32],
    (item, gain): (u32, f64),
    place: &Place,
    threads: usize,
) -> (Option<(u32, f64)>, usize) {
    let catalog = &judge.book.catalog;
    let stage = judge.stage(place.minute);
    let asked = counted(place.weights);
    let fights: Vec<(f64, &Fight)> = (0..3)
        .filter(|&scene| asked[scene])
        .flat_map(|scene| {
            stage.fights[scene]
                .iter()
                .map(move |f| (place.weights[scene] * f.share, f))
        })
        .collect();
    let Some(&main) = fights.iter().max_by(|a, b| a.0.total_cmp(&b.0)) else {
        return (None, 0);
    };
    let refused = AtomicUsize::new(0);
    // Over all that gold and speed outside of fights would account for.
    let ranked = |list: &[u32], fights: &[(f64, &Fight)]| -> Vec<(f64, u32)> {
        let base = worth(judge, &stage, fights, place.held, &refused);
        let counts: f64 = fights.iter().map(|(weight, _)| weight).sum();
        let all: f64 = place.weights.iter().sum();
        let mut ranked: Vec<(f64, u32)> = parallel::map(threads, list, |&id| {
            let items: Vec<HeldItem> = place
                .held
                .items()
                .iter()
                .copied()
                .chain([holding(judge, id)])
                .collect();
            // A few of the fights stand for all of them.
            let fought =
                (worth(judge, &stage, fights, &Held::new(items), &refused) - base) * all / counts;
            let speed = catalog.get(id).map_or(0.0, |other| other.speed) * SECONDS_PER_SPEED;
            (fought + speed - worth_of(catalog.price(id)), id)
        });
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        ranked
    };
    let others = others(judge, order, item, place.held);
    let looks = ranked(&others, &[main]);
    let tried: Vec<u32> = looks.iter().take(TRIED).map(|&(_, id)| id).collect();
    let best = ranked(&tried, &fights).first().copied();
    let mine = gain - worth_of(catalog.price(item));
    let calls = others.len() + 1 + (tried.len() + 1) * fights.len();
    (best.map(|(value, id)| (id, mine - value)), calls)
}
