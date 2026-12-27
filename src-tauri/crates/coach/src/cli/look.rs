//! The usual builds and a list of situations looked at together: what is brought, what is ranked
//! up and what is bought, as text to read and as JSON to compare.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;
use std::time::Instant;

use coach::{advise_perks_with, advise_skills_with, advise_with, Match, Page, Typical};
use serde::Serialize;

use super::args::parse;
use super::cases::words;
use super::load::{data, typical, write};
use super::names::Names;

/// How many of the usual builds go with each keystone and each spell next to Flash.
#[derive(Default, Serialize)]
struct Counts {
    builds: usize,
    keystones: BTreeMap<String, usize>,
    spells: BTreeMap<String, usize>,
}

#[derive(Serialize)]
struct Case {
    case: String,
    runes: Vec<String>,
    shards: Vec<String>,
    spells: Vec<String>,
    /// The best page with another keystone, by that keystone, and how far behind.
    other_keystone: Option<(String, f64)>,
    skills: String,
    first: String,
    order: Vec<String>,
    gain: f64,
    other_order: Option<(Vec<String>, f64)>,
    /// Milliseconds and questions of the page, the skills and the purchases.
    took: [f64; 3],
    questions: [usize; 3],
}

#[derive(Serialize)]
struct Look {
    counts: Counts,
    cases: Vec<Case>,
}

fn counts(names: &Names, table: &Typical) -> Counts {
    let mut out = Counts::default();
    for build in table.builds.values().flat_map(BTreeMap::values) {
        out.builds += 1;
        if let Some(&keystone) = build.runes.first() {
            *out.keystones.entry(names.rune(keystone)).or_default() += 1;
        }
        for &spell in build.spells.iter().filter(|&&id| id != 4) {
            *out.spells.entry(names.spell(spell)).or_default() += 1;
        }
    }
    out
}

/// The same people on the screens before the match.
fn before(known: &Match) -> Match {
    let mut before = Match {
        me: known.me.clone(),
        allies: known.allies.clone(),
        enemies: known.enemies.clone(),
        ..Match::default()
    };
    let seats = before.allies.iter_mut().chain(&mut before.enemies);
    for seat in seats.chain([&mut before.me]) {
        (seat.level, seat.items, seat.earned, seat.score) = (None, None, None, None);
    }
    before
}

fn with(known: &Match, page: &Page) -> Match {
    let mut known = known.clone();
    known.me.runes = Some(page.runes.clone());
    known.me.shards = Some(page.shards.clone());
    known.me.spells = Some(page.spells.clone());
    known
}

fn most_first(counts: &BTreeMap<String, usize>) -> String {
    let mut all: Vec<_> = counts.iter().collect();
    all.sort_by_key(|(name, count)| (std::cmp::Reverse(**count), *name));
    let told: Vec<String> = all
        .iter()
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    told.join(", ")
}

fn text(look: &Look) -> Result<String, std::fmt::Error> {
    let (mut out, counts) = (String::new(), &look.counts);
    writeln!(
        out,
        "keystones of {} builds: {}",
        counts.builds,
        most_first(&counts.keystones)
    )?;
    writeln!(
        out,
        "spells next to Flash: {}\n",
        most_first(&counts.spells)
    )?;
    for case in &look.cases {
        writeln!(out, "{}", case.case)?;
        writeln!(
            out,
            "  runes   {} | {}",
            case.runes.join(", "),
            case.shards.join(", ")
        )?;
        if let Some((name, behind)) = &case.other_keystone {
            writeln!(out, "          {name} is {behind:.3} s a minute behind")?;
        }
        writeln!(out, "  spells  {}", case.spells.join(", "))?;
        writeln!(out, "  skills  {} (first {})", case.skills, case.first)?;
        writeln!(
            out,
            "  items   {} ({:.2} s)",
            case.order.join(" > "),
            case.gain
        )?;
        if let Some((order, behind)) = &case.other_order {
            writeln!(
                out,
                "          {} is {behind:.2} s behind",
                order.join(" > ")
            )?;
        }
        let ([page, skills, items], asked) = (case.took, case.questions);
        writeln!(
            out,
            "  took    {page:.0} + {skills:.0} + {items:.0} ms, {asked:?} questions\n"
        )?;
    }
    Ok(out)
}

pub fn run(file: &str, output: &str) -> Result<(), String> {
    let lines = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let data = data()?;
    let names = Names::new(&data.sheets)?;
    let table = typical(&data)?;
    let mut cases = Vec::new();
    let lines = lines.lines().map(str::trim);
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let (name, what) = line
            .split_once('|')
            .ok_or(format!("{line}: no name before a |"))?;
        let asked = parse(&data.sheets, &names, &words(what))?;
        let (sheets, effort) = (&data.sheets, &asked.effort);
        let missing = || format!("{name}: no sheet");
        let begun = Instant::now();
        let perks =
            advise_perks_with(sheets, &table, &before(&asked.known), effort).ok_or_else(missing)?;
        let page = begun.elapsed().as_secs_f64();
        let known = with(&asked.known, &perks.page);
        let skills =
            advise_skills_with(sheets, &table, &before(&known), effort).ok_or_else(missing)?;
        let ranks = begun.elapsed().as_secs_f64();
        let mut known = known;
        known.me.skills = Some(skills.order.clone());
        let answer = advise_with(sheets, &table, &known, effort).ok_or_else(missing)?;
        let all = begun.elapsed().as_secs_f64();
        let list =
            |ids: &[u32], name: &dyn Fn(u32) -> String| ids.iter().map(|&id| name(id)).collect();
        let item = |id: u32| names.item(id);
        cases.push(Case {
            case: name.trim().to_string(),
            runes: list(&perks.page.runes, &|id| names.rune(id)),
            shards: list(&perks.page.shards, &|id| names.shard(id)),
            spells: list(&perks.page.spells, &|id| names.spell(id)),
            other_keystone: perks
                .second
                .map(|(page, behind)| (names.rune(page.runes[0]), behind)),
            skills: skills.order,
            first: skills.first,
            order: list(&answer.order, &item),
            gain: answer.gain,
            other_order: answer
                .runner_up
                .map(|(order, behind)| (list(&order, &item), behind)),
            took: [page, ranks - page, all - ranks].map(|seconds| (seconds * 1000.0).round()),
            questions: [perks.calls, skills.calls, answer.calls],
        });
    }
    let look = Look {
        counts: counts(&names, &table),
        cases,
    };
    let text = text(&look).map_err(|e| e.to_string())?;
    write(&Path::new(output).with_extension("json"), &look)?;
    std::fs::write(Path::new(output).with_extension("txt"), text)
        .map_err(|e| format!("{output}: {e}"))
}
