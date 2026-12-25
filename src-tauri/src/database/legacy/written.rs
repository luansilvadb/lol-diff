//! Which entries the old app's database builder wrote: folders, from the data folder down.

/// Whether the entry `name`, a folder or a file, may be in the folders `inside`.
pub type Rule = fn(inside: &[String], name: &str, folder: bool) -> bool;

const FILES: [&str; 5] = ["meta", "champions", "items", "runes", "summoners"];
/// A file and what a write that did not finish left in its place.
const WRITTEN: [&str; 2] = ["json", "tmp-write"];
/// Every app language of every version that built the database.
const LANGUAGES: [&str; 3] = ["pt-BR", "en", "pl"];
const ICONS: [&str; 5] = ["champion", "passive", "spell", "item", "summoner"];

fn split(name: &str) -> (&str, &str) {
    name.rsplit_once('.').unwrap_or((name, ""))
}

/// In a folder that meta.json and champions.json identify: any text and any icon.
pub fn by_a_base(inside: &[String], name: &str, folder: bool) -> bool {
    let (stem, extension) = split(name);
    match inside.first().map(String::as_str) {
        None if folder => ["texts", "img"].contains(&name),
        None => FILES.contains(&stem) && WRITTEN.contains(&extension),
        Some("texts") => !folder && WRITTEN.contains(&extension),
        _ => folder || extension == "png",
    }
}

/// In a folder nothing identifies: only the builder's own names, each where it put them.
pub fn by_the_builder(inside: &[String], name: &str, folder: bool) -> bool {
    let (stem, extension) = split(name);
    let icon = !folder && extension == "png";
    let inside: Vec<&str> = inside.iter().map(String::as_str).collect();
    match inside[..] {
        [] if folder => ["texts", "img"].contains(&name),
        [] => FILES.contains(&stem) && WRITTEN.contains(&extension),
        ["texts"] => !folder && LANGUAGES.contains(&stem) && WRITTEN.contains(&extension),
        ["img"] => folder && (ICONS.contains(&name) || name == "perk-images"),
        ["img", "perk-images"] => folder && ["Styles", "StatMods"].contains(&name),
        // The tree icons; under each tree a folder per rune, and a rune or two right in the tree's.
        ["img", "perk-images", "Styles"] | ["img", "perk-images", "Styles", _] => folder || icon,
        // Where a rune's icon ends: nothing was written deeper.
        ["img", "perk-images", "Styles", _, _] => icon,
        ["img", "perk-images", "StatMods"] => icon,
        ["img", kind] => icon && ICONS.contains(&kind),
        _ => false,
    }
}
