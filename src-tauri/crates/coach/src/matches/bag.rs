//! What the simulator sees in the bag each one really had: the fight with it, less the same fight
//! with nothing in it, and how much of that comes from what kind of number.

use advisor::{Catalog, Lane};
use combat::{Fighter, Scene, SimError};
use fighters::Sheets;

use super::fought::{blunt, fought, soft, Fought};
use super::group::{Class, Situation};
use super::moment::{Moment, Person};
use super::worth::{in_stats, Stats};
use crate::judge::credited;

/// Seconds of a bag in one fight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pieces {
    /// In a fight of all ten, as the simulator says and as the engine counts it.
    pub team: f64,
    pub counted: f64,
    /// How much of `team` goes away without its health, armor and magic resist, and without its
    /// numbers of damage. The rest is what its effects do, and what the two do together.
    pub defense: f64,
    pub damage: f64,
    /// Against whoever has the same lane, alone and just as well equipped as they were.
    pub duel: f64,
}

/// The names of the parts, in the order `Pieces::parts` gives them in.
pub const PIECES: [&str; 3] = ["raw defense", "damage numbers", "effects"];

impl Pieces {
    pub fn parts(&self) -> [f64; 3] {
        [self.defense, self.damage, self.effects()]
    }

    pub fn effects(&self) -> f64 {
        self.team - self.defense - self.damage
    }

    /// `defense` as the engine counts it.
    pub fn defense_counted(&self) -> f64 {
        self.defense - (self.team - self.counted)
    }
}

/// The bag of one player at one minute, and what is known of the match. Gold is in thousands.
#[derive(Clone, Debug)]
pub struct Bag {
    pub game: u32,
    pub minute: f64,
    pub champion: String,
    pub lane: Lane,
    pub class: Class,
    pub won: bool,
    pub gold: f64,
    pub level: f64,
    /// Of the team over the other.
    pub lead: f64,
    pub situation: Situation,
    pub stats: Stats,
    pub value: Pieces,
    /// The same fight with the bag empty: how it goes, and the seconds lost by dying, mine, those
    /// of my team and those of the enemies. It is all that is there before a bag is chosen.
    pub rest: [f64; 4],
}

/// The side of the one looked at, the others, and whether it is the first of the two.
struct Sides<'m> {
    people: &'m [Person],
    others: &'m [Person],
    first: bool,
    theirs: Vec<Fighter>,
}

impl Sides<'_> {
    /// The fight of all ten with `me` in the place `at`.
    fn with(&self, at: usize, me: &Fighter) -> Result<Fought, SimError> {
        let mut mine: Vec<Fighter> = self.people.iter().map(|one| one.full.clone()).collect();
        if let Some(place) = mine.get_mut(at) {
            place.clone_from(me);
        }
        fought(Scene::TeamFight, self.first, &mine, &self.theirs)
    }

    fn value(&self, at: usize, whole: f64) -> Result<(Pieces, [f64; 4]), SimError> {
        let Some(me) = self.people.get(at) else {
            return Ok(Default::default());
        };
        let bare = self.with(at, &me.bare)?;
        let judged = self.with(at, &credited(me.full.clone(), &me.bare.stats))?;
        let foe = self.others.iter().find(|foe| foe.lane == me.lane);
        let duel = foe.map(|foe| -> Result<f64, SimError> {
            let one = std::slice::from_ref::<Fighter>;
            let duel = |me| fought(Scene::Lane, self.first, one(me), one(&foe.full));
            Ok(duel(&me.full)?.margin - duel(&me.bare)?.margin)
        });
        let mine = bare.mine.get(at).copied().unwrap_or(0.0);
        let value = Pieces {
            team: whole - bare.margin,
            counted: judged.margin - bare.margin,
            defense: whole - self.with(at, &soft(&me.full, &me.bare))?.margin,
            damage: whole - self.with(at, &blunt(&me.full, &me.bare))?.margin,
            duel: duel.transpose()?.unwrap_or(0.0),
        };
        let allies = bare.mine.iter().sum::<f64>() - mine;
        Ok((value, [bare.margin, mine, allies, bare.theirs]))
    }
}

/// Every bag of a moment. An error when some fight is refused.
pub fn bags(sheets: &Sheets, catalog: &Catalog, moment: &Moment) -> Result<Vec<Bag>, SimError> {
    let mut out = Vec::with_capacity(10);
    let team =
        |side: &[Person]| -> Vec<Fighter> { side.iter().map(|one| one.full.clone()).collect() };
    let [one, two] = &moment.sides;
    for (side, (people, others)) in [(one, two), (two, one)].into_iter().enumerate() {
        let first = side == 0;
        let theirs = team(others);
        let whole = fought(Scene::TeamFight, first, &team(people), &theirs)?.margin;
        let sides = Sides {
            people,
            others,
            first,
            theirs,
        };
        let lead = moment.lead(side) / 1000.0;
        for (at, me) in people.iter().enumerate() {
            let (value, rest) = sides.value(at, whole)?;
            out.push(Bag {
                game: moment.game,
                minute: moment.minute,
                champion: me.champion.clone(),
                lane: me.lane,
                class: Class::of(sheets, &me.champion),
                won: moment.first_won == first,
                gold: me.seen.gold / 1000.0,
                level: f64::from(me.seen.level),
                lead,
                situation: Situation::of(lead),
                stats: in_stats(sheets, catalog, &me.seen.items),
                value,
                rest,
            });
        }
    }
    Ok(out)
}
