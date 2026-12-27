//! The TypeScript types of the database, written from the structs of this crate, so the app reads
//! the files by the same names and types Rust writes them with. The test fails when the file in
//! the app is out of date; `UPDATE_TYPES=1 cargo test -p gamedata` writes it again.

use std::path::Path;

use ts_rs::{Config, TS};

use crate::*;

const FILE: &str = "../../../src/core/data/generatedTypes.ts";
/// The longest type kept on one line.
const SHORT: usize = 100;

fn declarations() -> Vec<String> {
    let cfg = Config::default();
    macro_rules! declare {
        ($($type:ty),*) => { vec![$(export(<$type>::docs(), &<$type>::decl(&cfg))),*] };
    }
    declare![
        DbMeta,
        DamageType,
        ChampionSpell,
        ChampionScaling,
        Champion,
        ItemFeatures,
        ItemEffectText,
        Item,
        Rune,
        RuneTree,
        Shard,
        RuneData,
        SummonerSpell,
        RawDatabase,
        PassiveText,
        SpellText,
        ChampionTexts,
        ItemText,
        RuneText,
        SummonerText,
        DbTexts,
        Verdict,
        ProgressLane,
        ProgressTotal,
        ProgressTier,
        ProgressReading,
        ProgressFile
    ]
}

fn export(docs: Option<String>, declaration: &str) -> String {
    format!("{}export {}\n", docs.unwrap_or_default(), lines(declaration))
}

/// ts-rs writes a whole object on one line. A short one without comments stays so, as the app
/// writes its own; in the others each field goes on its own line, under its comment.
fn lines(declaration: &str) -> String {
    let Some((head, body)) = declaration.split_once(" = { ") else {
        return declaration.to_string();
    };
    let body = body.strip_suffix(" };").unwrap_or(body);
    let short = format!("{head} = {{ {} }};", body.trim_end().trim_end_matches(','));
    if !body.contains("/*") && short.len() <= SHORT {
        return short;
    }
    let fields: String = fields(body).iter().flat_map(|field| field.trim().lines()).map(|line| format!("  {line}\n")).collect();
    format!("{head} = {{\n{fields}}};")
}

/// The body cut at the commas that separate fields: not those of a generic type or of a comment.
fn fields(body: &str) -> Vec<String> {
    let (mut fields, mut field, mut depth, mut comment) = (Vec::new(), String::new(), 0usize, false);
    for character in body.chars() {
        field.push(character);
        comment = match comment {
            true => !field.ends_with("*/"),
            false => field.ends_with("/*"),
        };
        if comment {
            continue;
        }
        match character {
            '{' | '<' | '(' | '[' => depth += 1,
            '}' | '>' | ')' | ']' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => fields.push(std::mem::take(&mut field)),
            _ => {}
        }
    }
    fields.push(field);
    fields
}

fn render() -> String {
    let roles: Vec<String> = ROLES.iter().map(|role| format!("'{role}'")).collect();
    let header = format!(
        "// Generated from the gamedata crate (src-tauri/crates/gamedata): do not edit.\n\
         // `UPDATE_TYPES=1 cargo test -p gamedata` writes it again.\n\n\
         /** The layout of the database: a base of another one is not read. */\n\
         export const SCHEMA = {SCHEMA};\n\n\
         export type Role = {};\n",
        roles.join(" | ")
    );
    format!("{header}\n{}", declarations().join("\n"))
}

#[test]
fn the_types_in_the_app_are_those_of_this_crate() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);
    let wanted = render();
    if std::env::var_os("UPDATE_TYPES").is_some() {
        std::fs::write(&path, &wanted).unwrap();
    }
    let found = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(found == wanted, "{} is out of date: run UPDATE_TYPES=1 cargo test -p gamedata", path.display());
}
