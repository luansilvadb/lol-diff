//! The one call the app makes.

use advisor::{advise, Catalog, Config, Kind, Player, Request};
use fighters::Sheets;

use crate::answer::Answer;
use crate::book::Book;
use crate::effort::Effort;
use crate::future::Actor;
use crate::judge::{MatchJudge, Simulator};
use crate::known::{fill, spent, Match};
use crate::lineup::Party;
use crate::signals::{candidates, situation, starter, Cut};
use crate::typical::Typical;

/// The enemies are looked at as they will be this many minutes from now.
pub(crate) const SOON: f64 = 0.5;
/// Before this minute, not knowing my items means I have none yet.
const OPENING: f64 = 1.5;

/// Everything needed to ask the planner.
pub(crate) struct Question<'a> {
    pub judge: MatchJudge<'a>,
    pub request: Request,
    pub cut: Cut,
    /// The starting item chosen, already counted as bought in the request.
    pub start: Option<u32>,
}

/// My seat as the match goes, with the gold I am seen to have counted in.
fn my_seat(book: &Book, known: &Match) -> Match {
    let mut known = known.clone();
    let me = &mut known.me;
    if me.items.is_none() && known.minute <= OPENING {
        me.items = Some(Vec::new());
    }
    if let (None, Some(gold), Some(items)) = (me.earned, known.gold, &me.items) {
        me.earned = Some(gold + spent(&book.catalog, items.iter().map(|item| item.id)));
    }
    known
}

/// Everyone in the match, and me among them. `None` when no sheet describes my champion.
pub(crate) fn field<'a>(
    book: &'a Book<'a>,
    known: &Match,
    simulator: Simulator,
    lineups: usize,
) -> Option<MatchJudge<'a>> {
    let filled = fill(book, &my_seat(book, known));
    let seat = &filled.mine[0];
    let me = Actor::new(book, seat, seat.seat.champion.as_deref()?, filled.minute);
    let party = Party::new(book, &filled, lineups);
    let other = Party::otherwise(book, &filled, lineups);
    Some(MatchJudge::new(book, me, party, simulator).or(other))
}

/// The question before anyone looks at which items are worth weighing: with every item there is.
pub(crate) fn opening<'a>(
    book: &'a Book<'a>,
    known: &Match,
    simulator: Simulator,
    lineups: usize,
) -> Option<Question<'a>> {
    let judge = field(book, known, simulator, lineups)?;
    let minute = judge.me.player.minute;
    let mut player = Player {
        gold: known.gold.unwrap_or(judge.me.player.gold),
        ..judge.me.player.clone()
    };
    let start = starter(&judge, minute, player.gold);
    if let Some(id) = start {
        player.gold -= book.catalog.price(id);
        player.owned.push(advisor::Owned { id, since: minute });
    }
    let situation = situation(&judge, known, minute);
    let request = Request {
        player,
        situation,
        candidates: None,
        previous: known.previous.clone(),
        last_purchase: known.last_purchase,
        // Before the first minion everyone is in base.
        in_base: known.in_base || minute <= OPENING,
    };
    Some(Question {
        judge,
        request,
        cut: Cut::default(),
        start,
    })
}

pub(crate) fn question<'a>(
    book: &'a Book<'a>,
    known: &Match,
    simulator: Simulator,
    lineups: usize,
) -> Option<Question<'a>> {
    let mut asked = opening(book, known, simulator, lineups)?;
    let request = &mut asked.request;
    asked.cut = candidates(&asked.judge, request.player.minute, &request.situation);
    request.candidates = Some(asked.cut.kept.clone());
    Some(asked)
}

fn boots(catalog: &Catalog, order: &[u32], ready: &[(u32, f64)]) -> Option<(u32, Option<f64>)> {
    let is_pair = |id: &u32| catalog.get(*id).is_some_and(|i| i.kind == Kind::Boots);
    let id = order.iter().copied().find(is_pair)?;
    let at = ready.iter().find(|(target, _)| *target == id);
    Some((id, at.map(|&(_, minute)| minute)))
}

/// What to buy in this match. `None` when no sheet describes my champion. The same match always
/// gets the same answer.
pub fn advise_match(sheets: &Sheets, typical: &Typical, known: &Match) -> Option<Answer> {
    advise_with(sheets, typical, known, &Effort::default())
}

/// `advise_match` with a say in how much work it may take.
pub fn advise_with(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<Answer> {
    let book = Book::new(sheets, typical);
    let asked = question(&book, known, effort.simulator(), effort.lineups)?;
    Some(answer(&book, &asked, &effort.planner))
}

pub(crate) fn answer(book: &Book, asked: &Question, config: &Config) -> Answer {
    let advice = advise(&book.catalog, &asked.judge, &asked.request, config);
    let mut shop = advice.shop;
    if let Some(id) = asked.start {
        shop.buy.insert(0, id);
        shop.cost += book.catalog.price(id);
        shop.save = false;
    }
    Answer {
        boots: boots(&book.catalog, &advice.order, &advice.ready),
        order: advice.order,
        ready: advice.ready,
        buy_now: shop,
        gain: advice.gain,
        runner_up: advice.runner_up,
        kept: advice.kept,
        previous: advice.previous,
        calls: advice.calls,
        refused: asked.judge.refused(),
    }
}
