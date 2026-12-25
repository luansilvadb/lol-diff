//! What runes bring that no fight shows, in the seconds a minute `advisor` counts the same thing
//! in when an item gives it: gold is worth what gold buys, a point of move speed what it costs,
//! and health given back in the lane the potion it saves.

use advisor::economy::growth::units_per_minute;
use advisor::{worth_of, Held, Kind, Lane, LANES_LAST, SECONDS_PER_SPEED};
use combat::Stats;
use gamedata::gear::{Growth, GrowthEvent, RuneSheet, Source, UtilityKind};
use gamedata::kit::{Factor, Formula, Scope, Stat};

use crate::book::Book;
use crate::future::Actor;

const TRIUMPH: u32 = 9111;
const ABSORB_LIFE: u32 = 9101;
const RELENTLESS_HUNTER: u32 = 8105;
const TREASURE_HUNTER: u32 = 8135;
const FIRST_STRIKE: u32 = 8369;
const MAGICAL_FOOTWEAR: u32 = 8304;
const CASH_BACK: u32 = 8321;
const TRIPLE_TONIC: u32 = 8313;
const BISCUITS: u32 = 8345;
/// Those whose every line of utility is weighed here.
const WEIGHED: [u32; 7] = [
    TRIUMPH,
    ABSORB_LIFE,
    RELENTLESS_HUNTER,
    TREASURE_HUNTER,
    MAGICAL_FOOTWEAR,
    CASH_BACK,
    BISCUITS,
];
const POTION: u32 = 2003;

/// Enemies there are to take down for the first time.
const ENEMIES: f64 = 5.0;
/// The free boots come at this minute, sooner by this part of one for each takedown.
const FOOTWEAR_AT: f64 = 12.0;
const FOOTWEAR_SOONER: f64 = 0.75;
/// The elixir of gold comes at this level.
const AVARICE: u8 = 3;
/// Either side strikes first as often as the other.
const FIRST: f64 = 0.5;

/// Whether a rune does something nobody here has a value for.
pub(super) fn unseen(rune: &RuneSheet) -> bool {
    !rune.utility.is_empty() && !WEIGHED.contains(&rune.id)
}

/// Whether that is all it does.
pub(super) fn blind(rune: &RuneSheet) -> bool {
    let grows = rune.growth.iter().any(|g| !g.per_unit.is_empty());
    unseen(rune) && rune.pieces.is_empty() && !grows
}

/// How often something happens to an ordinary player, in a minute.
fn often(event: GrowthEvent, lane: Lane) -> f64 {
    let sources = vec![Source { event, units: 1.0 }];
    let growth = Growth {
        sources,
        ..Growth::default()
    };
    units_per_minute(&growth, lane)
}

/// Different enemies taken down after `takedowns`, each as likely as the others.
fn different(takedowns: f64) -> f64 {
    ENEMIES * (1.0 - (1.0 - 1.0 / ENEMIES).powf(takedowns))
}

/// Me at one minute, with a page and the items of the path.
pub(super) struct Moment<'a> {
    pub minute: f64,
    pub held: &'a Held,
    pub stats: &'a Stats,
    /// Fights I am in, a minute.
    pub fights: f64,
}

impl Moment<'_> {
    fn read(&self, formula: &Formula, level: u8, stacks: f64) -> f64 {
        formula.value(1, level, &|factor| match factor {
            Factor::Stacks(_) => stacks,
            Factor::Stat(of) if of.stat == Stat::Health && of.scope == Scope::Total => {
                self.stats.health
            }
            _ => 0.0,
        })
    }
}

/// Gold a point of health costs in the shop's potion.
fn health_price(book: &Book) -> f64 {
    let sheet = book.items.iter().find(|item| item.id == POTION);
    let heal = sheet.and_then(|item| item.utility.iter().find_map(|u| u.amount.as_ref()));
    let heal = heal.map_or(0.0, |amount| amount.value(1, 1, &|_| 0.0));
    if heal > 0.0 {
        book.catalog.price(POTION) / heal
    } else {
        0.0
    }
}

/// Gold a rune has brought by now, or has saved.
fn gold(book: &Book, me: &Actor, rune: &RuneSheet, now: &Moment) -> f64 {
    let level = me.level_at(now.minute);
    let of = |kind: UtilityKind| {
        let mut lines = rune.utility.iter().filter(|line| line.kind == kind);
        lines.find_map(|line| line.amount.as_ref())
    };
    let amount = |stacks: f64| of(UtilityKind::Gold).map_or(0.0, |f| now.read(f, level, stacks));
    let takedowns = often(GrowthEvent::Takedown, me.lane) * now.minute;
    match rune.id {
        TRIUMPH => takedowns * amount(0.0),
        TREASURE_HUNTER => {
            // Each one brings more than the one before.
            let met = different(takedowns);
            let whole: f64 = (0..met as u32).map(|n| amount(f64::from(n))).sum();
            whole + met.fract() * amount(met.floor())
        }
        FIRST_STRIKE => FIRST * now.fights * now.minute * amount(0.0),
        MAGICAL_FOOTWEAR => {
            // Until they come the pair is missed as much as the gold it takes is worth elsewhere:
            // that is the price a point of speed is counted at.
            let sooner = 1.0 + FOOTWEAR_SOONER * often(GrowthEvent::Takedown, me.lane);
            if now.minute >= FOOTWEAR_AT / sooner {
                amount(0.0)
            } else {
                0.0
            }
        }
        CASH_BACK => {
            let items = now
                .held
                .items()
                .iter()
                .filter_map(|i| book.catalog.get(i.id));
            let finished = items.filter(|item| item.kind == Kind::Finished);
            finished.map(|item| item.price).sum::<f64>() * amount(0.0)
        }
        TRIPLE_TONIC if level >= AVARICE => amount(0.0),
        BISCUITS => {
            let Some((growth, heal)) = rune.growth.first().zip(of(UtilityKind::LaneSustain)) else {
                return 0.0;
            };
            let units = units_per_minute(growth, me.lane) * now.minute.min(LANES_LAST);
            let units = growth.max.map_or(units, |max| units.min(max));
            units * now.read(heal, level, 0.0) * health_price(book)
        }
        ABSORB_LIFE => {
            let Some(heal) = of(UtilityKind::LaneSustain) else {
                return 0.0;
            };
            let minutes = (0..now.minute.min(LANES_LAST) as u32).map(f64::from);
            let healed = minutes.map(|minute| now.read(heal, me.level_at(minute + 0.5), 0.0));
            let kills = often(GrowthEvent::MinionKill, me.lane);
            healed.sum::<f64>() * kills * health_price(book)
        }
        _ => 0.0,
    }
}

/// Points of speed out of fights that `stats` do not have.
fn speed(me: &Actor, rune: &RuneSheet, now: &Moment) -> f64 {
    let met = different(often(GrowthEvent::Takedown, me.lane) * now.minute);
    let lines = rune.utility.iter();
    let speed = lines.filter(|line| line.kind == UtilityKind::OutOfCombatSpeed);
    let amounts = speed.filter_map(|line| line.amount.as_ref());
    amounts
        .map(|f| now.read(f, me.level_at(now.minute), met))
        .sum()
}

/// Seconds a minute that `me` gets at this moment out of what no fight shows.
pub(super) fn outside(book: &Book, me: &Actor, now: &Moment) -> f64 {
    let runes = book.sheets.runes();
    let mine = runes.filter(|rune| me.perks.runes.contains(&rune.id));
    let (gold, speed) = mine.fold((0.0, now.stats.move_speed), |(g, s), rune| {
        (g + gold(book, me, rune, now), s + speed(me, rune, now))
    });
    worth_of(gold) + speed * SECONDS_PER_SPEED
}
