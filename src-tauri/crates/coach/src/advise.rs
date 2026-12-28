//! The one call the app makes.

use advisor::economy::income::{gold_at, level_at};
use advisor::{advise, Catalog, Config, Kind, Player, Request};
use fighters::Sheets;

use crate::answer::Answer;
use crate::book::Book;
use crate::effort::Effort;
use crate::future::Actor;
use crate::judge::{How, MatchJudge};
use crate::known::{fill, FreeBoots, Item, Match};
use crate::lineup::Party;
use crate::problem::Problem;
use crate::signals::{candidates, situation, starter, Cut};
use crate::tested::Allowed;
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
        let boots = FreeBoots::of_seat(book.sheets, me, &[]);
        let ids = items.iter().map(|item| item.id);
        me.earned = Some(gold + boots.paid(&book.catalog, known.minute, ids));
    }
    known
}

/// Everyone in the match, and me among them. `None` when no sheet describes my champion.
pub(crate) fn field<'a>(
    book: &'a Book<'a>,
    known: &Match,
    how: How,
    lineups: usize,
) -> Option<MatchJudge<'a>> {
    let filled = fill(book, &my_seat(book, known));
    let [seat, ..] = &filled.mine;
    let me = Actor::new(book, seat, seat.seat.champion.as_deref()?, filled.minute);
    let party = Party::new(book, &filled, lineups);
    let other = Party::otherwise(book, &filled, lineups);
    Some(MatchJudge::new(book, me, party, how).or(other))
}

/// The match with me as strong as is usual by now, holding what I hold. `None` when I am, to the
/// coin: a match that is only nearly the usual one would be the one odd answer among those of
/// people with a little more and a little less. And `None` when my level was seen: my gold is then
/// only what I can buy, every fight is the same, and one judge answers for both.
fn usual<'a>(
    book: &'a Book<'a>,
    known: &Match,
    me: &Actor,
    how: How,
    lineups: usize,
) -> Option<MatchJudge<'a>> {
    let (lane, minute) = (me.lane, me.player.minute);
    let gold = gold_at(lane, minute);
    let seen = known.me.level.is_some();
    if seen || (me.player.earned == gold && me.level == level_at(lane, minute)) {
        return None;
    }
    let mut known = known.clone();
    // When they were bought is only a guess from my gold: here it is one from the usual gold.
    let owned = me.player.owned.iter().map(|one| Item {
        id: one.id,
        since: None,
    });
    let seat = &mut known.me;
    seat.items = seat.items.take().or(Some(owned.collect()));
    seat.earned = Some(gold);
    seat.score = None;
    field(book, &known, how, lineups)
}

/// The question before anyone looks at which items are worth weighing: with every item there is.
pub(crate) fn opening<'a>(
    book: &'a Book<'a>,
    known: &Match,
    how: How,
    lineups: usize,
) -> Option<Question<'a>> {
    let judge = field(book, known, how, lineups)?;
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
        previous: known.previous.clone(),
        last_purchase: known.last_purchase,
        // Before the first minion everyone is in base.
        in_base: known.in_base || minute <= OPENING,
        ..Request::default()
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
    how: How,
    lineups: usize,
) -> Option<Question<'a>> {
    let mut asked = opening(book, known, how.clone(), lineups)?;
    let usual = usual(book, known, &asked.judge.me, how, lineups);
    asked.judge = asked.judge.against_usual(usual);
    let judge = asked.judge.as_usual();
    let request = &asked.request;
    asked.cut = candidates(judge, request.player.minute, &request.situation);
    asked.allow(known, Allowed::to_me(&asked.judge));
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
pub fn advise_with(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Option<Answer> {
    try_advise(sheets, typical, known, effort).ok()
}

/// `advise_with`, telling why when there is no answer.
pub fn try_advise(
    sheets: &Sheets,
    typical: &Typical,
    known: &Match,
    effort: &Effort,
) -> Result<Answer, Problem> {
    let book = Book::new(sheets, typical);
    let asked = question(&book, known, effort.how(), effort.lineups).ok_or(Problem::NoSheet)?;
    effort.stop.unless(answer(&book, &asked, &effort.planner))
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
        also: advice.also,
        kept: advice.kept,
        swapped: advice.swapped,
        previous: advice.previous,
        calls: advice.calls,
        refused: asked.judge.refused(),
    }
}
