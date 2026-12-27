//! What would take the place of an item.

use advisor::{worth_of, Held, HeldItem, Kind, SECONDS_PER_SPEED};

use super::look::Look;
use crate::judge::{Fight, MatchJudge};
use crate::parallel;
use crate::tested::Allowed;
use crate::typical::holding;

/// Others weighed in every fight, after a look at all of them in the one that counts most.
const TRIED: usize = 10;

/// The best item to have where another is, and what it is worth there over its price. The gold one
/// costs more than the other counts as what gold usually brings, so that a dear item is not ahead
/// for being dear.
pub(super) struct Second {
    pub best: Option<(f64, u32)>,
    /// Fights it took.
    pub calls: usize,
}

/// What could be tried in one place, and in which fights, each with what it counts for.
struct Asked<'l, 'b> {
    look: &'l Look<'b>,
    ids: Vec<u32>,
    fights: Vec<(f64, &'l Fight)>,
}

/// What could be bought instead: boots for boots, nothing that cannot be held with the others, and
/// only what could have been recommended there.
fn others(judge: &MatchJudge, order: &[u32], look: &Look) -> Vec<u32> {
    let catalog = &judge.book.catalog;
    let Some(kind) = catalog.get(look.item).map(|item| item.kind) else {
        return Vec::new();
    };
    let whole = |id: &u32| {
        let kind = catalog.get(*id).map(|item| item.kind);
        !matches!(
            kind,
            None | Some(Kind::Component | Kind::BasicBoots | Kind::Extra)
        )
    };
    let held = look.without.items().iter().map(|item| item.id);
    let kept: Vec<u32> = held.filter(whole).collect();
    let fits = |id: u32| {
        let with = [kept.as_slice(), &[id]].concat();
        !order.contains(&id) && !look.without.has(id) && catalog.legal(&with)
    };
    let allowed = Allowed::to_me(judge);
    let owned = judge.me.player.owned.iter();
    let before: Vec<u32> = owned.filter_map(|one| catalog.bought_as(one.id)).collect();
    let whole_build = [before.as_slice(), order].concat();
    let tried = |id: u32| allowed.instead(&whole_build, look.item, id);
    let same = catalog.iter().filter(|other| other.kind == kind);
    let mine = same.filter(|other| !other.ranged_only || judge.me.player.ranged);
    mine.map(|other| other.id)
        .filter(|&id| fits(id) && tried(id))
        .collect()
}

/// What holding `held` brings in `fights`.
fn worth(judge: &MatchJudge, look: &Look, fights: &[(f64, &Fight)], held: &Held) -> f64 {
    let ready = |alone: bool| {
        let body = if alone {
            &look.stage.alone
        } else {
            &look.stage.joined
        };
        let any = fights.iter().any(|(_, fight)| fight.alone() == alone);
        body.as_ref().filter(|_| any).map(|body| body.judged(held))
    };
    let (alone, joined) = (ready(true), ready(false));
    let margins = fights.iter().filter_map(|(weight, fight)| {
        let me = if fight.alone() { &alone } else { &joined };
        Some(weight * fight.margin(me.as_ref()?, judge.ring()))
    });
    margins.sum()
}

/// For each place, what is tried in it, best first, over all that gold and speed outside of fights
/// would account for.
fn ranked(judge: &MatchJudge, asked: &[Asked], threads: usize) -> Vec<Vec<(f64, u32)>> {
    let catalog = &judge.book.catalog;
    let jobs: Vec<(&Asked, Option<u32>)> = asked
        .iter()
        .flat_map(|one| {
            let ids = one.ids.iter().copied().map(Some);
            std::iter::once(None).chain(ids).map(move |id| (one, id))
        })
        .collect();
    let fought = parallel::map(threads, &jobs, |(one, id)| {
        let more: Option<HeldItem> = id.map(|id| holding(judge, id));
        let items = one.look.without.items().iter().copied().chain(more);
        worth(judge, one.look, &one.fights, &Held::new(items.collect()))
    });
    let mut left = fought.into_iter();
    let each = asked.iter().map(|one| {
        let base = left.next().unwrap_or(0.0);
        // A few of the fights stand for all of them, where there is any.
        let counts: f64 = one.fights.iter().map(|(weight, _)| weight).sum();
        let often = one.look.weights.iter().sum::<f64>();
        let scale = if counts > 0.0 { often / counts } else { 0.0 };
        let values = one.ids.iter().zip(left.by_ref().take(one.ids.len()));
        let mut all: Vec<(f64, u32)> = values
            .map(|(&id, with)| {
                let speed = catalog.get(id).map_or(0.0, |other| other.speed) * SECONDS_PER_SPEED;
                let fought = (with - base) * scale;
                (fought + speed - worth_of(catalog.price(id)), id)
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        all
    });
    each.collect()
}

/// The second of each of `looks`, items of `order`.
pub(super) fn seconds(
    judge: &MatchJudge,
    order: &[u32],
    looks: &[Look],
    threads: usize,
) -> Vec<Second> {
    let weighed: Vec<Vec<(f64, &Fight)>> = looks
        .iter()
        .map(|look| {
            let fights = look.fights().into_iter();
            let weigh = |(scene, fight): (advisor::Scene, _)| (*scene.of(&look.weights), fight);
            let fights = fights.map(weigh);
            fights
                .map(|(often, fight): (f64, &Fight)| (often * fight.share, fight))
                .collect()
        })
        .collect();
    let main = |fights: &Vec<(f64, _)>| fights.iter().copied().max_by(|a, b| a.0.total_cmp(&b.0));
    let first: Vec<Asked> = looks
        .iter()
        .zip(&weighed)
        .map(|(look, fights)| Asked {
            look,
            ids: others(judge, order, look),
            fights: main(fights).into_iter().collect(),
        })
        .collect();
    let looked = ranked(judge, &first, threads);
    let closer: Vec<Asked> = looks
        .iter()
        .zip(weighed)
        .zip(looked)
        .map(|((look, fights), looked)| Asked {
            look,
            ids: looked.into_iter().take(TRIED).map(|(_, id)| id).collect(),
            fights,
        })
        .collect();
    let best = ranked(judge, &closer, threads).into_iter();
    let calls = |one: &Asked| (one.ids.len() + 1) * one.fights.len();
    best.zip(first.iter().zip(&closer))
        .map(|(best, (first, closer))| Second {
            best: best.first().copied(),
            calls: calls(first) + calls(closer),
        })
        .collect()
}
