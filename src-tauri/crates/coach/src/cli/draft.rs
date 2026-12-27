//! `coach draft`: what the table of strength says of one draft.

use coach::draft::{Draft, Note, Part, Source, Taken};
use coach::Seat;
use gamedata::DamageType;

use super::args::team;
use super::load::{damage_types, data, strength};
use super::names::lane;

/// Picks shown before the last one.
const SHOWN: usize = 3;

fn part(one: &Part) -> String {
    let from = match &one.from {
        Source::Lane { gold } => format!("lane {gold:+.0} gold"),
        Source::Later => "after the lane".to_string(),
        Source::Against { champion, gold } => format!("against {champion} {gold:+.0} gold"),
        Source::OneType(DamageType::Ad) => "only physical damage".to_string(),
        Source::OneType(DamageType::Ap) => "only magic damage".to_string(),
    };
    format!("{from} {:+.1}", one.wins)
}

fn told(note: &Note) -> String {
    let parts: Vec<String> = note.parts.iter().map(part).collect();
    let known = note.own.map_or("too few matches".to_string(), |own| {
        format!("{} matches ±{:.1}", own.matches, own.wins.margin)
    });
    format!("{:+.1} ({}; {known})", note.wins, parts.join(", "))
}

pub fn run(place: &str, args: &[String]) -> Result<(), String> {
    let data = data()?;
    let mut draft = Draft {
        lane: lane(place).ok_or(format!("{place}: not a lane"))?,
        ..Draft::default()
    };
    let mut also = Vec::new();
    let seats = |text: &str| -> Result<Vec<Taken>, String> {
        let taken = |seat: Seat| {
            Some(Taken {
                champion: seat.champion?,
                lane: seat.lane,
            })
        };
        let team = team(&data.sheets, text, 0.0)?;
        Ok(team.into_iter().filter_map(taken).collect())
    };
    let mut left = args.iter();
    while let Some(arg) = left.next() {
        let mut value = || left.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--vs" => draft.enemies = seats(value()?)?,
            "--with" => draft.allies = seats(value()?)?,
            "--ban" => draft.banned = value()?.split(',').map(str::to_string).collect(),
            champion => also.push(champion.to_string()),
        }
    }
    let (table, types) = (strength()?, damage_types()?);
    let damage = |id: &str| types.get(id).copied();
    let notes = table.notes(&draft, &damage);
    let others = also.iter().map(|id| table.note(&draft, id, &damage));
    let others: Vec<Note> = others.collect();
    for note in notes.iter().take(SHOWN).chain(notes.last()).chain(&others) {
        println!("{:<14} {}", note.champion, told(note));
    }
    println!("{} champions are free", notes.len());
    Ok(())
}
