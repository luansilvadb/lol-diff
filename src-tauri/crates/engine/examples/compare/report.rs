//! The comparison as files: everything for a program to read, the widest gaps for a person.

use std::error::Error;
use std::fmt::Write;
use std::path::Path;

use serde::Serialize;
use serde_json::{json, Value};

use crate::teams::Team;

const SHOWN: usize = 40;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub champion: String,
    pub lane: String,
    pub team: String,
    pub old: Vec<u32>,
    pub new: Vec<u32>,
    pub old_seconds: f64,
    pub new_seconds: f64,
}

impl Row {
    fn gap(&self) -> f64 {
        self.new_seconds - self.old_seconds
    }
}

fn summary(teams: &[Team], rows: &[Row]) -> String {
    let mut text = String::new();
    for team in teams {
        let mut gaps: Vec<f64> = rows.iter().filter(|row| row.team == team.name).map(Row::gap).collect();
        gaps.sort_by(f64::total_cmp);
        let Some(middle) = gaps.get(gaps.len() / 2) else { continue };
        let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
        let behind = gaps.iter().filter(|gap| **gap < 0.0).count();
        let _ = writeln!(text, "{} ({})", team.name, team.champions.join(", "));
        let _ = write!(text, "  novo menos antigo: média {mean:+.2} s, mediana {middle:+.2} s; ");
        let _ = writeln!(text, "novo atrás em {behind} de {}", gaps.len());
    }
    text
}

const TITLE: &str = "Motor antigo e motor novo, lado a lado

Segundos de luta por minuto de partida, segundo o simulador, a mais do que sem comprar nada.

";

pub fn write(folder: &Path, teams: &[Team], rows: &[Row], texts: &str) -> Result<(), Box<dyn Error>> {
    let texts: Value = serde_json::from_str(texts).unwrap_or_default();
    let name = |id: &u32| texts["items"][id.to_string()]["name"].as_str().map_or_else(|| id.to_string(), String::from);
    let names = |ids: &[u32]| ids.iter().map(name).collect::<Vec<_>>().join(" > ");
    let mut widest: Vec<&Row> = rows.iter().collect();
    widest.sort_by(|a, b| b.gap().abs().total_cmp(&a.gap().abs()));
    let mut text = String::from(TITLE);
    text += &summary(teams, rows);
    let _ = writeln!(text, "\nAs {SHOWN} maiores diferenças\n");
    for row in widest.into_iter().take(SHOWN) {
        let _ = writeln!(text, "{} ({}) contra {}: {:+.2} s", row.champion, row.lane, row.team, row.gap());
        let _ = writeln!(text, "  antigo {:.2} s: {}", row.old_seconds, names(&row.old));
        let _ = writeln!(text, "  novo   {:.2} s: {}\n", row.new_seconds, names(&row.new));
    }
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("lado-a-lado.txt"), text)?;
    let teams: Vec<Value> = teams.iter().map(|team| json!({ "name": team.name, "champions": team.champions })).collect();
    std::fs::write(folder.join("lado-a-lado.json"), serde_json::to_string(&json!({ "teams": teams, "rows": rows }))?)?;
    Ok(())
}
