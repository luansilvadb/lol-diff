//! A tooltip as sentences of plain text, keeping where each meaningful tag was: the tags are what
//! says that a number is magic damage, a shield or a control.

use std::ops::Range;

use lazy_regex::regex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Physical,
    Magic,
    True,
    Healing,
    Shield,
    Speed,
    AttackSpeed,
    Status,
}

fn tag(name: &str) -> Option<Tag> {
    Some(match name.to_ascii_lowercase().as_str() {
        "physicaldamage" => Tag::Physical,
        "magicdamage" => Tag::Magic,
        "truedamage" => Tag::True,
        "healing" | "heal" | "lifesteal" | "omnivamp" => Tag::Healing,
        "shield" => Tag::Shield,
        "speed" => Tag::Speed,
        "attackspeed" => Tag::AttackSpeed,
        "status" | "slow" => Tag::Status,
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct Span {
    pub tag: Tag,
    pub range: Range<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Sentence {
    pub text: String,
    pub spans: Vec<Span>,
    /// In a part that only holds after an upgrade or in another state ("Evolved:", "Shadow Assassin:").
    pub upgraded: bool,
    /// Under "Passive:": what it gives needs no cast and may well last for ever.
    pub passive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Tooltip {
    pub sentences: Vec<Sentence>,
    /// The small print: whether it applies on-hit effects, can critically strike and so on.
    pub rules: String,
}

struct Writer {
    done: Vec<Sentence>,
    open: Vec<(Tag, usize)>,
    now: Sentence,
    /// A line break with nothing after it yet: a second one ends the paragraph.
    broke: bool,
}

impl Writer {
    // Tags still open carry over to the next sentence.
    fn close(&mut self) {
        let end = self.now.text.len();
        let open = self.open.iter_mut().map(|(tag, start)| {
            let span = Span { tag: *tag, range: *start..end };
            *start = 0;
            span
        });
        self.now.spans.extend(open.filter(|s| !s.range.is_empty()));
        let (upgraded, passive) = (self.now.upgraded, self.now.passive);
        let finished = std::mem::replace(&mut self.now, Sentence { upgraded, passive, ..Default::default() });
        if !finished.text.trim().is_empty() {
            self.done.push(finished);
        }
    }

    fn text(&mut self, text: &str) {
        let mut rest = text;
        // A period before a space and a capital ends a sentence; "1.5 seconds" does not.
        while let Some(found) = regex!(r"[.!]\s+(?:[A-Z]|$)").find(rest) {
            let capital = rest[..found.end()].ends_with(|c: char| c.is_ascii_uppercase());
            let end = found.end() - usize::from(capital);
            self.now.text.push_str(&rest[..end]);
            self.close();
            rest = &rest[end..];
        }
        self.now.text.push_str(rest);
        self.broke &= text.trim().is_empty();
        // The label of a part; "Empowered Attacks gain…" is a plain sentence, not one.
        let variant = regex!(
            r"^\s*(?:Upgraded|Evolved|Empowered|Augmented|Augment|Shadow Assassin|Darkin Slayer|Awaken|Fury Bonus|Max Ferocity|Danger Zone|Mortal Will Bonus|Best Friend Bonus|Fire at Will|Death's Daughter|Raise Morale|Power Chord|Transcendent State)(?:\s+[A-Z-]\w*){0,2}\s*:"
        );
        self.now.upgraded |= variant.is_match(&self.now.text);
        if regex!(r"^\s*(?:Active|Toggle|Recast|Release)\b[^:.]{0,30}:").is_match(&self.now.text) {
            self.now.passive = false;
        }
        self.now.passive |= regex!(r"^\s*Passive\b[^:.]{0,30}:").is_match(&self.now.text);
    }

    fn element(&mut self, closing: bool, name: &str) {
        if name.eq_ignore_ascii_case("br") || name.eq_ignore_ascii_case("li") {
            self.close();
            self.now.upgraded = false;
            self.now.passive &= !self.broke;
            self.broke = true;
        } else if let Some(tag) = tag(name) {
            if !closing {
                self.open.push((tag, self.now.text.len()));
            } else if let Some(at) = self.open.iter().rposition(|(open, _)| *open == tag) {
                let (tag, start) = self.open.remove(at);
                self.now.spans.push(Span { tag, range: start..self.now.text.len() });
            }
        } else if name.eq_ignore_ascii_case("evolve") && !closing {
            self.now.upgraded = true;
        }
    }
}

pub fn read(tooltip: &str) -> Tooltip {
    let small = regex!(r"(?is)<(rules|specialRules)>(.*?)</(rules|specialRules)>");
    let rules = small.captures_iter(tooltip).filter_map(|c| c.get(2)).map(|m| m.as_str());
    let rules = rules.collect::<Vec<_>>().join(" ");
    let body = small.replace_all(tooltip, "<br>");
    let body = regex!(r"%i:\w+%").replace_all(&body, "").replace("&nbsp;", " ");
    let mut writer = Writer { done: Vec::new(), open: Vec::new(), now: Sentence::default(), broke: false };
    let mut at = 0;
    for element in regex!(r"<\s*(/?)\s*([a-zA-Z][\w]*)[^>]*>").captures_iter(&body) {
        let (Some(whole), Some(slash), Some(name)) = (element.get(0), element.get(1), element.get(2)) else {
            continue;
        };
        writer.text(&body[at..whole.start()]);
        writer.element(!slash.is_empty(), name.as_str());
        at = whole.end();
    }
    writer.text(&body[at..]);
    writer.close();
    Tooltip { sentences: writer.done, rules }
}
