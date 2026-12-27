//! The note of a pick: how many more matches in 100 it wins than the usual pick of the lane, with
//! these others in the draft. Everything in it was counted from real matches, and it says from
//! where each part comes.

use advisor::Lane;
use gamedata::DamageType;

use super::damage::{only, Damage, DEALERS};
use super::seats::Draft;
use super::strength::{Own, Strength};
use crate::known::LANES;

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// The gold it is ahead by in its lane at 14 minutes, whoever it meets.
    Lane { gold: f64 },
    /// What it wins beyond what its lane explains.
    Later,
    /// The gold left over against this one, after what both usually have.
    Against { champion: String, gold: f64 },
    /// With it the team deals only this type of damage.
    OneType(DamageType),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub wins: f64,
    pub from: Source,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub champion: String,
    /// Wins in 100 over the usual pick of the lane: all the parts together.
    pub wins: f64,
    pub parts: Vec<Part>,
    /// What is known of the champion in this lane. None with too few matches: it then counts as
    /// the usual pick.
    pub own: Option<Own>,
}

/// A draft as the picks of one lane are told in it.
struct Reader<'a> {
    table: &'a Strength,
    lane: Lane,
    facing: Option<&'a str>,
    /// The one type all the other damage of the team is of.
    short: Option<DamageType>,
    damage: Damage<'a>,
}

impl<'a> Reader<'a> {
    fn new(table: &'a Strength, draft: &'a Draft, damage: Damage<'a>) -> Reader<'a> {
        let at = |team: &[(Lane, &'a str)], lane: Lane| {
            let mut team = team.iter();
            team.find(|(of, _)| *of == lane).map(|(_, id)| *id)
        };
        let allies = draft.allies(table);
        let dealers = LANES.into_iter().take(DEALERS);
        let others = dealers.clone().filter(|&lane| lane != draft.lane);
        let dealt = only(others.map(|lane| damage(at(&allies, lane)?)));
        let deals = dealers.into_iter().any(|lane| lane == draft.lane);
        Reader {
            table,
            lane: draft.lane,
            facing: at(&draft.enemies(table), draft.lane),
            short: dealt.filter(|_| deals),
            damage,
        }
    }

    /// The lane's share of what a champion wins, and the rest of it: some lead their lane and lose
    /// it later, and the whole is what was counted.
    fn strength(&self, own: &Own) -> [Part; 2] {
        let gold = own.gold.worth;
        let lane = self.table.lane(self.lane).lead.worth * gold / 100.0;
        let from = Source::Lane { gold };
        let later = own.wins.worth - lane;
        [(lane, from), (later, Source::Later)].map(|(wins, from)| Part { wins, from })
    }

    fn against(&self, champion: &str) -> Option<Part> {
        let pairs = self.table.lane(self.lane).pairs.as_ref()?;
        let facing = self.facing?;
        let gold = pairs.between(champion, facing)?.gold.worth;
        let wins = pairs.wins(gold)?;
        let champion = facing.to_string();
        let from = Source::Against { champion, gold };
        Some(Part { wins, from })
    }

    fn one_type(&self, champion: &str) -> Option<Part> {
        let short = self.short?;
        let same = (self.damage)(champion) == Some(short);
        let wins = self.table.one_type(short).filter(|_| same)?;
        let from = Source::OneType(short);
        Some(Part { wins, from })
    }

    fn note(&self, champion: &str) -> Note {
        let own = self.table.own(champion, self.lane).copied();
        let strength = own.map(|own| self.strength(&own));
        let mut parts: Vec<Part> = strength.into_iter().flatten().collect();
        // The gold left over is what the usual gold of both does not explain: without the usual
        // gold of this one there is nothing to be left over.
        parts.extend(own.and_then(|_| self.against(champion)));
        parts.extend(self.one_type(champion));
        Note {
            champion: champion.to_string(),
            wins: parts.iter().map(|part| part.wins).sum(),
            parts,
            own,
        }
    }
}

impl Strength {
    /// Every champion met often enough in the lane that is still free, best first.
    pub fn notes(&self, draft: &Draft, damage: Damage) -> Vec<Note> {
        let reader = Reader::new(self, draft, damage);
        let known = self.lane(draft.lane).champions.keys();
        let free = known.filter(|champion| draft.is_free(champion));
        let mut notes: Vec<Note> = free.map(|champion| reader.note(champion)).collect();
        notes.sort_by(|a, b| b.wins.total_cmp(&a.wins));
        notes
    }

    /// The note of any champion.
    pub fn note(&self, draft: &Draft, champion: &str, damage: Damage) -> Note {
        Reader::new(self, draft, damage).note(champion)
    }
}
