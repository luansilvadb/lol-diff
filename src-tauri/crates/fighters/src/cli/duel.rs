use combat::{simulate_explained, Fighter, Part, Scene, Source};
use fighters::Origins;

use super::ask::Asked;
use super::{files, Done};

/// `duel <champion> <level> [items...] vs <champion> <level> [items...]`
pub fn duel(words: &[&str]) -> Done {
    let sheets = files::sheets()?;
    let middle = words.iter().position(|word| *word == "vs").ok_or("the two sides are separated by vs")?;
    let sides = [&words[..middle], &words[middle + 1..]];
    let mut made: Vec<(String, Fighter, Origins)> = Vec::new();
    for side in sides {
        let asked = Asked::read(&sheets, side)?;
        let (fighter, origins) = asked.prepared(&sheets)?.explained(&asked.items);
        made.push((asked.person.champion, fighter, origins));
    }
    let [mine, theirs] = made.as_slice() else { return Err("two sides are needed".into()) };
    for (name, scene) in [("lane", Scene::Lane), ("encounter", Scene::Encounter)] {
        let sides = (std::slice::from_ref(&mine.1), std::slice::from_ref(&theirs.1));
        let (outcome, parts) = simulate_explained(scene, sides.0, sides.1)?;
        println!(
            "{name}: {} takes {:.1} s, {} takes {:.1} s, margin {:+.1} s",
            mine.0, outcome.time_to_kill, theirs.0, outcome.time_to_die, outcome.margin
        );
        report(&mine.0, &mine.2, parts.iter().filter(|part| part.mine));
        report(&theirs.0, &theirs.2, parts.iter().filter(|part| !part.mine));
    }
    Ok(())
}

/// The times above are as if nobody left; what each thing did is not, so one does not divide the
/// other.
fn report<'p>(name: &str, origins: &Origins, parts: impl Iterator<Item = &'p Part>) {
    let mut parts: Vec<&Part> = parts.collect();
    parts.sort_by(|a, b| (b.damage + b.aid + b.mitigated).total_cmp(&(a.damage + a.aid + a.mitigated)));
    let total: f64 = parts.iter().map(|part| part.damage).sum();
    println!("  {name}: {total:.0} damage, each part weighed by the chance of the fight getting that far");
    let named = |list: &[String], n: usize| list.get(n).cloned().unwrap_or_default();
    for part in parts {
        let source = match part.source {
            Source::Ability(n) => format!("ability {n} ({})", named(&origins.abilities, n)),
            Source::Effect(n) => format!("effect {n} ({})", named(&origins.effects, n)),
            other => format!("{other:?}"),
        };
        println!(
            "    {source:<40} damage {:>6.0}  aid {:>6.0}  kept off {:>6.0}  control {:>4.1} s",
            part.damage, part.aid, part.mitigated, part.control_seconds
        );
    }
}
