//! Whole effects told in one sentence. Each reading gives back the names of the numbers it took,
//! none where the text does not say it.

use gamedata::gear::{Condition, DamageFilter, Effect, Growth, GrowthEvent, On, Ramp, RampBy, Source, Trigger};
use lazy_regex::{regex, Captures};

use super::{told, words, Shown};
use crate::calc::{constant, mul};
use crate::make::{amplify, grant, Out, PieceExt, Read, Reader};
use crate::written;

type Names = Vec<String>;

fn shown(found: &Captures, at: usize) -> Option<Shown> {
    Some(Shown::new(found.get(at)?.as_str(), found.get(at + 1).map_or("", |sign| sign.as_str())))
}

/// How many steps of `each` it takes to `most`. The game's figures are rounded, so a count that
/// all but comes out whole is whole.
pub fn steps(most: f64, each: f64) -> f64 {
    let steps = most / each;
    let whole = steps.round();
    if (steps - whole).abs() < 0.01 * whole {
        whole
    } else {
        steps
    }
}

/// "Gain X of a stat on takedown, up to Y", kept for the whole match.
pub fn per_takedown(r: &Reader, out: &mut Out) -> Read<Names> {
    let text = told(r.text);
    let sentence = regex!(
        r"(?i)gains? (?:an additional )?\+?@([^@\s]+)@(%?) ([a-z ]+?) (?:on|per|for each) (?:champion )?takedowns?\b(?:,? (?:stacking )?up to \+?@([^@\s]+)@(%?)( times)?)?"
    );
    let Some(found) = sentence.captures(&text) else { return Ok(Names::new()) };
    let Some(each) = shown(&found, 1) else { return Ok(Names::new()) };
    let Some(stat) = words::stat(&found[3], &found[2] == "%") else { return Ok(Names::new()) };
    let most = shown(&found, 4);
    let max = match &most {
        Some(times) if found.get(6).is_some() => Some(times.number(r)?),
        Some(most) => Some(steps(most.number(r)?, each.number(r)?)),
        None => None,
    };
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(stat, each.read(r)?, None)],
        max,
        sources: vec![Source { event: GrowthEvent::Takedown, units: 1.0 }],
        ..Default::default()
    });
    Ok([Some(each), most].into_iter().flatten().map(|number| number.name()).collect())
}

/// "Each second in combat, deal X% more damage", up to a cap or without one.
pub fn each_second(r: &Reader, out: &mut Out) -> Read<Names> {
    let text = told(r.text);
    let sentence = regex!(
        r"(?i)each second\b[^.]*? deals? (?:an additional |a bonus )?\+?@([^@\s]+)@(%) (?:bonus |increased |extra |additional )?damage\b( as true damage)?(?:[^.]*? up to @([^@\s]+)@(%?))?"
    );
    if !regex!(r"(?i)\bin combat\b").is_match(&text) {
        return Ok(Names::new());
    }
    let Some(found) = sentence.captures(&text) else { return Ok(Names::new()) };
    let Some(each) = shown(&found, 1) else { return Ok(Names::new()) };
    let (per_second, cap) = (each.number(r)?, shown(&found, 4));
    let full = match &cap {
        Some(cap) => cap.number(r)? / per_second,
        None => {
            out.review(format!("{}: it has no cap, so it is written up to the longest fight there is", r.name));
            written::LONGEST_FIGHT.value
        }
    };
    if found.get(3).is_some() {
        out.review(format!("{}: the true damage is taken as that share of what the resistances let through", r.name));
    }
    let ramp = Ramp { by: RampBy::CombatSeconds, from: 0.0, to: full, least: 0.0 };
    let more = amplify(constant(per_second * full), DamageFilter::All, None, Some(ramp));
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]);
    Ok([Some(each), cap].into_iter().flatten().map(|number| number.name()).collect())
}

/// Healing past full health kept as a shield: one figure, or so many of something that each hold one.
pub fn overhealing(r: &Reader, out: &mut Out) -> Read<Names> {
    let text = told(r.text);
    if !regex!(r"(?i)\boverheal|\bexcess heal|\bheal\w* (?:past|above|beyond) (?:full|max\w*) health").is_match(&text) {
        return Ok(Names::new());
    }
    let several = regex!(r"(?i)up to @([^@\s]+)@() [a-z ]+, each \w+ up to @([^@\s]+)@() (?:of )?shield");
    let single = regex!(r"(?i)\bshield\w*\b[^.@]*@([^@\s]+)@()");
    let numbers: Vec<Shown> = match (several.captures(&text), single.captures(&text)) {
        (Some(found), _) => [shown(&found, 1), shown(&found, 3)].into_iter().flatten().collect(),
        (None, Some(found)) => shown(&found, 1).into_iter().collect(),
        (None, None) => return Ok(Names::new()),
    };
    let cap = numbers.iter().try_fold(constant(1.0), |all, number| Ok::<_, String>(mul(all, number.read(r)?)))?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![Effect::Overheal { cap }]);
    out.review(format!("{}: only what drains heal feeds it, and it may be full as a fight starts", r.name));
    Ok(numbers.iter().map(Shown::name).collect())
}

/// "While above X% Health, gain Y of a stat", and the same below.
pub fn at_health(r: &Reader, out: &mut Out) -> Read<Names> {
    let text = told(r.text);
    let sentence = regex!(
        r"(?i)while (above|below) @([^@\s]+)@(%?) (?:of your )?(?:maximum |max )?health,? (?:you )?gain (?:an additional |a bonus |an? )?\+?@([^@\s]+)@(%?) ([a-z ]+)"
    );
    let Some(found) = sentence.captures(&text) else { return Ok(Names::new()) };
    let (Some(limit), Some(amount)) = (shown(&found, 2), shown(&found, 4)) else { return Ok(Names::new()) };
    let Some(stat) = words::stat(&found[6], &found[5] == "%") else { return Ok(Names::new()) };
    let share = limit.number(r)?;
    let above = found[1].eq_ignore_ascii_case("above");
    let when = if above { Condition::OwnerAbove(share) } else { Condition::OwnerBelow(share) };
    let more = vec![grant(stat, amount.read(r)?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, more).when(when);
    Ok(vec![limit.name(), amount.name()])
}

/// Every one of them the text says.
pub fn read(r: &Reader, out: &mut Out) -> Names {
    let mut names = Names::new();
    for sentence in [per_takedown, each_second, overhealing, at_health] {
        match sentence(r, out) {
            Ok(more) => names.extend(more),
            Err(why) => out.unresolved(r.name, &why),
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::steps;

    #[test]
    fn a_count_that_all_but_comes_out_whole_is_whole() {
        assert_eq!(steps(0.06, 0.006), 10.0);
        assert_eq!(steps(0.06, 0.004002), 15.0);
        assert_eq!(steps(0.3, 0.10005), 3.0);
        assert_eq!(steps(0.1, 0.04), 2.5);
    }
}
