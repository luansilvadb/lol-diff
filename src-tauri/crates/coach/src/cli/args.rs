//! `build`'s arguments as a match.

use coach::{main_lane, usual_gold, Effort, Item, Match, Seat};
use fighters::Sheets;

use super::names::{lane, Names};

#[derive(Default)]
pub struct Asked {
    pub known: Match,
    pub explain: bool,
    pub effort: Effort,
    /// Of `perks`: times items and runes are chosen for each other, 0 for the usual.
    pub passes: usize,
}

/// Splits on commas; names with spaces come quoted from the shell or from a line of `cases`.
fn pieces(text: &str) -> impl Iterator<Item = &str> {
    text.split(',')
        .map(str::trim)
        .filter(|piece| !piece.is_empty())
}

/// `lane=champion` or `lane=champion+gold`, one after the other.
pub fn team(sheets: &Sheets, text: &str, minute: f64) -> Result<Vec<Seat>, String> {
    let seat = |piece: &str| {
        let (place, who) = piece
            .split_once('=')
            .ok_or(format!("{piece}: not lane=champion"))?;
        let place = lane(place).ok_or(format!("{place}: not a lane"))?;
        let (name, lead) = match who.split_once('+') {
            Some((name, lead)) => {
                let lead: f64 = lead.parse().map_err(|_| format!("{lead}: not gold"))?;
                (name, Some(lead))
            }
            None => (who, None),
        };
        let mut seat = Seat::at(&champion(sheets, name)?, place);
        seat.earned = lead.map(|lead| usual_gold(place, minute) + lead);
        Ok(seat)
    };
    pieces(text).map(seat).collect()
}

fn champion(sheets: &Sheets, name: &str) -> Result<String, String> {
    let found = sheets.champions().find(|c| c.id.eq_ignore_ascii_case(name));
    found
        .map(|c| c.id.clone())
        .ok_or_else(|| format!("no champion {name}"))
}

pub fn parse(sheets: &Sheets, names: &Names, args: &[String]) -> Result<Asked, String> {
    let mut asked = Asked::default();
    let (mut vs, mut with) = (String::new(), String::new());
    let mut left = args.iter();
    let number = |text: &str| {
        text.parse::<f64>()
            .map_err(|_| format!("{text}: not a number"))
    };
    while let Some(arg) = left.next() {
        let mut value = || left.next().ok_or(format!("{arg} needs a value"));
        let known = &mut asked.known;
        match arg.as_str() {
            "--vs" => vs = value()?.clone(),
            "--with" => with = value()?.clone(),
            "--minute" => known.minute = number(value()?)?,
            "--gold" => known.gold = Some(number(value()?)?),
            "--base" => known.in_base = true,
            "--items" => {
                let item = |piece: &str| {
                    Ok(Item {
                        id: names.find(piece)?,
                        since: None,
                    })
                };
                known.me.items = Some(pieces(value()?).map(item).collect::<Result<_, String>>()?);
            }
            "--level" => known.me.level = Some(number(value()?)? as u8),
            "--ranks" => {
                let ranks = pieces(value()?).map(|rank| Ok(number(rank)? as u8));
                let ranks: Vec<u8> = ranks.collect::<Result<_, String>>()?;
                let four = ranks.try_into().map_err(|_| "--ranks takes four numbers")?;
                known.me.ranks = Some(four);
            }
            "--explain" => asked.explain = true,
            "--steady" => asked.effort.steady = true,
            "--passes" => asked.passes = number(value()?)?.max(1.0) as usize,
            "--threads" => asked.effort.planner.threads = number(value()?)?.max(1.0) as usize,
            name if known.me.champion.is_none() => {
                known.me.champion = Some(champion(sheets, name)?);
            }
            place => known.me.lane = Some(lane(place).ok_or(format!("{place}: not a lane"))?),
        }
    }
    let known = &mut asked.known;
    let me = known.me.champion.as_ref().ok_or("which champion?")?;
    known.me.lane = known.me.lane.or_else(|| main_lane(sheets, me));
    known.enemies = team(sheets, &vs, known.minute)?;
    known.allies = team(sheets, &with, known.minute)?;
    Ok(asked)
}
