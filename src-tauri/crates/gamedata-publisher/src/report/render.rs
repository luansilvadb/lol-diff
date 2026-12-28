//! The summary as plain text and as the Markdown of a GitHub job summary.

use gamedata::cdn::codes;
use gamedata_builder::time::iso_millis;
use std::time::{Duration, UNIX_EPOCH};

use super::{Outcome, Report};

/// Lines of one list; the rest are counted.
const SHOWN: usize = 40;

fn headline(report: &Report) -> String {
    let release = report.release.map_or("none".to_string(), |release| release.to_string());
    let patch = report.patch.as_deref().unwrap_or("unknown");
    let since = |since: u64| iso_millis(UNIX_EPOCH + Duration::from_secs(since));
    let what = match report.outcome {
        Outcome::Published => "published a new release".to_string(),
        Outcome::Approved => "published the approved data".to_string(),
        Outcome::RolledBack => "went back to older data".to_string(),
        Outcome::Unchanged => "nothing new to publish".to_string(),
        Outcome::StillHeld => "newer data is still held".to_string(),
        Outcome::Held => "new data is HELD".to_string(),
        Outcome::SourcesDown { since: at } => format!("could not fetch everything since {}, will try again", since(at)),
        Outcome::SourcesDownTooLong { since: at } => format!("sources or icons UNAVAILABLE since {}", since(at)),
    };
    format!("{what} (patch {patch}, release {release})")
}

// Downloaded names are data: one line each, and no markup of their own.
fn tidy(line: &str, markdown: bool) -> String {
    let line: String = line.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    if markdown {
        line.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('`', "'")
    } else {
        line
    }
}

// Before everything else: what follows was published, or held, with no proof behind its sheets.
fn unchecked(report: &Report) -> Option<(String, Vec<String>)> {
    let why = report.unchecked.clone()?;
    let what = match report.outcome {
        Outcome::Published | Outcome::Approved => "PUBLISHED WITHOUT being checked",
        _ => "NOT checked",
    };
    Some((format!("Combat sheets {what}, the proof did not run"), vec![why]))
}

fn sections(report: &Report) -> Vec<(String, Vec<String>)> {
    let mut all: Vec<_> = unchecked(report).into_iter().collect();
    let mut counts = Vec::new();
    if let Some((champions, items)) = report.records {
        counts.push(format!("{champions} champions, {items} items"));
    }
    if let Some(icons) = report.icons {
        counts.push(format!("{} icons: {} downloaded, {} reused", icons.total, icons.downloaded, icons.reused));
    }
    all.push(("Database".to_string(), counts));
    let rolled_back = report.reasons.iter().any(|r| r.code == codes::ROLLED_BACK);
    let approve = match (report.approvable, rolled_back) {
        (false, _) => "`approve` cannot publish it",
        // A hold lasts while the sources change: the numbers of an older mail may have moved.
        (true, false) => "`approve` can publish it: what is stored is the latest build judged",
        (true, true) => "`approve` can publish what is stored: the withdrawn data, or a build judged since",
    };
    let mut reasons: Vec<String> = report.reasons.iter().map(|r| format!("{}: {}", r.code, r.detail)).collect();
    if !reasons.is_empty() {
        reasons.push(approve.replace('`', ""));
    }
    all.push(("Held because".to_string(), reasons));
    all.push(("Sheets under study".to_string(), report.studied.clone()));
    all.push(("Sheets kept as published".to_string(), report.kept.clone()));
    all.push(("Sheets that jumped with our code, the game's data as it was".to_string(), report.jumped.clone()));
    all.push(("Newly not understood by the reading".to_string(), report.newly_unread.clone()));
    all.push(("New champions".to_string(), report.new_champions.clone()));
    all.push(("New items".to_string(), report.new_items.clone()));
    all.push(("Numbers changed".to_string(), report.numbers.iter().map(ToString::to_string).collect()));
    if let Some(builds) = &report.builds {
        let mut lines = vec![format!("{:.1}% of {} unchanged", builds.same_percent, builds.compared)];
        if !builds.changed.is_empty() {
            lines.push(format!("changed: {}", builds.changed.join(", ")));
        }
        all.push(("Main builds".to_string(), lines));
    }
    all.push(("No combat sheet".to_string(), report.sheets.missing.clone()));
    all.push(("Sheets to review".to_string(), report.sheets.review.clone()));
    all.push(("Warnings".to_string(), report.warnings.clone()));
    all.retain(|(_, lines)| !lines.is_empty());
    all
}

fn render(report: &Report, markdown: bool) -> String {
    let title = tidy(&headline(report), markdown);
    let mut out = if markdown { format!("## Game data: {title}\n") } else { format!("gamedata: {title}\n") };
    for (name, lines) in sections(report) {
        let total = lines.len();
        out += &if markdown { format!("\n### {name} ({total})\n\n") } else { format!("{name} ({total}):\n") };
        let bullet = if markdown { "-" } else { "  -" };
        for line in lines.iter().take(SHOWN) {
            out += &format!("{bullet} {}\n", tidy(line, markdown));
        }
        if total > SHOWN {
            out += &format!("{bullet} and {} more\n", total - SHOWN);
        }
    }
    out
}

pub fn text(report: &Report) -> String {
    render(report, false)
}

pub fn markdown(report: &Report) -> String {
    render(report, true)
}
