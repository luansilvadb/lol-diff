//! The shop's composed tooltip, cut into effects. Its main text has five sections: requirements,
//! stats, passives, actives and flavour; the passives and actives are the effects. A name in
//! `<passive>` or `<active>` on a line of its own, or followed by a colon, starts one.

use lazy_regex::regex;

use super::Unsolved;

const PASSIVES: usize = 2;
const ACTIVES: usize = 3;
const SECTIONS: usize = 5;

/// One effect, its text still in the game's markup.
pub(super) struct Block {
    pub name: String,
    pub active: bool,
    pub text: String,
}

/// The passive and the active section of a composed tooltip.
pub(super) fn effect_sections(composed: &str) -> Result<[&str; 2], Unsolved> {
    let main = regex!(r"(?s)<mainText>(.*)</mainText>").captures(composed).and_then(|c| c.get(1));
    let main = main.ok_or_else(|| Unsolved::Other("a tooltip without main text".into()))?.as_str();
    let section = regex!(r"(?s)<section>(.*?)</section>");
    let sections: Vec<&str> = section.captures_iter(main).filter_map(|c| c.get(1)).map(|m| m.as_str()).collect();
    match (sections.len(), sections.get(PASSIVES), sections.get(ACTIVES)) {
        (SECTIONS, Some(passives), Some(actives)) => Ok([passives, actives]),
        (count, ..) => Err(Unsolved::Other(format!("a tooltip of {count} sections instead of {SECTIONS}"))),
    }
}

struct Heading {
    /// Where the line of the heading starts and where the effect before it ends.
    starts: usize,
    ends: usize,
    name: String,
    active: bool,
}

fn headings(section: &str) -> Vec<Heading> {
    let heading =
        regex!(r"(^|<br\s*/?>|<li>)((?:\s|%i:\w+%)*)<(passive|active)>([^<]*)</(?:passive|active)>");
    // A name that is part of a sentence is followed by more of it.
    let alone = regex!(r"^(?:\s|%i:\w+%)*(?:\((?:[^()<]|<[^>]*>)*\)[^<()]{0,20})?\s*(?:<br\s*/?>|<li>|$)");
    let found = heading.captures_iter(section).filter_map(|c| {
        let (whole, line, icons, tag, name) = (c.get(0)?, c.get(1)?, c.get(2)?, c.get(3)?, c.get(4)?);
        let name = name.as_str().trim();
        (name.ends_with(':') || alone.is_match(&section[whole.end()..])).then(|| Heading {
            starts: line.start(),
            ends: whole.end(),
            name: name.trim_end_matches([':', '.', ' ']).to_string(),
            active: tag.as_str() == "active" || icons.as_str().contains("%i:activeEffect%"),
        })
    });
    found.collect()
}

// Nothing but icons, a cooldown and line breaks: it belongs to the effect after it.
fn is_lead_in(text: &str) -> bool {
    regex!(r"^(?:\s|%i:\w+%|<br\s*/?>|<li>|\([^()]*\))*$").is_match(text)
}

/// The effects of one section, in order. Text before the first name is an effect without one.
pub(super) fn blocks(section: &str) -> Vec<Block> {
    // "ACTIVE" and "Active -" name nothing: they only say the effect after them is used.
    let generic = regex!(r"(?i)<active>\s*(?:active|ativos?|ativa)\s*(?:[-–—:][^<]*)?</active>");
    let section = generic.replace_all(section, "%i:activeEffect%");
    let found = headings(&section);
    let preamble = &section[..found.first().map_or(section.len(), |heading| heading.starts)];
    let used = preamble.contains("%i:activeEffect%");
    let lead_in = if found.is_empty() || !is_lead_in(preamble) { "" } else { preamble };
    let mut blocks = Vec::new();
    if lead_in.is_empty() {
        blocks.push(Block { name: String::new(), active: used, text: preamble.to_string() });
    }
    for (index, heading) in found.iter().enumerate() {
        let end = found.get(index + 1).map_or(section.len(), |next| next.starts);
        let lead_in = if index == 0 { regex!(r"<br\s*/?>|<li>").replace_all(lead_in, " ") } else { "".into() };
        blocks.push(Block {
            name: heading.name.clone(),
            active: heading.active || (index == 0 && used),
            text: format!("{lead_in}{}", &section[heading.ends..end.max(heading.ends)]),
        });
    }
    blocks
}
