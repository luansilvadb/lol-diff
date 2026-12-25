//! How much of the sheets the reading understood: what a new patch is checked against.

use std::collections::BTreeMap;
use std::fmt;

use gamedata::kit::{Ability, HitKind, Kit};

#[derive(Debug, Default, PartialEq)]
pub struct Coverage {
    pub champions: usize,
    pub abilities: usize,
    pub with_damage: usize,
    pub with_healing: usize,
    pub with_shield: usize,
    pub with_control: usize,
    pub with_mechanics: usize,
    /// "champion slot" by what is missing and why.
    pub unresolved: BTreeMap<String, Vec<String>>,
    /// The champions whose sheet asks for a complement, with the reasons.
    pub review: BTreeMap<String, Vec<String>>,
}

// "control Stun" and "Magic TotalDamage" are grouped, their names being told in the examples.
fn group(what: &str) -> &str {
    match what.split(' ').next().unwrap_or(what) {
        "Physical" | "Magic" | "True" | "Heal" | "Shield" => "value",
        first => first,
    }
}

impl Coverage {
    fn ability(&mut self, champion: &str, ability: &Ability) {
        self.abilities += 1;
        let has = |kinds: &[HitKind]| usize::from(ability.hits.iter().any(|h| kinds.contains(&h.kind)));
        self.with_damage += has(&[HitKind::Physical, HitKind::Magic, HitKind::True]);
        self.with_healing += has(&[HitKind::Heal]);
        self.with_shield += has(&[HitKind::Shield]);
        self.with_control += usize::from(!ability.controls.is_empty());
        let form = ability.form.as_ref().map(|f| format!("/{f}")).unwrap_or_default();
        for missing in &ability.unresolved {
            let key = format!("{}: {}", group(&missing.what), missing.why);
            self.unresolved.entry(key).or_default().push(format!("{champion} {:?}{form}", ability.slot));
        }
    }
}

pub fn coverage<'a>(kits: impl IntoIterator<Item = &'a Kit>) -> Coverage {
    let mut found = Coverage::default();
    for kit in kits {
        found.champions += 1;
        found.with_mechanics += usize::from(!kit.mechanics.is_empty());
        for ability in &kit.abilities {
            found.ability(&kit.champion, ability);
        }
        if !kit.review.is_empty() {
            found.review.insert(kit.champion.clone(), kit.review.clone());
        }
    }
    found
}

impl fmt::Display for Coverage {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(out, "{} champions, {} abilities", self.champions, self.abilities)?;
        writeln!(out, "with damage {}, healing {}, shield {}", self.with_damage, self.with_healing, self.with_shield)?;
        writeln!(out, "with control {}; champions with mechanics {}", self.with_control, self.with_mechanics)?;
        writeln!(out, "\nUnresolved:")?;
        for (why, at) in &self.unresolved {
            writeln!(out, "  {} x {why} [{}]", at.len(), at.join(", "))?;
        }
        writeln!(out, "\nSheets that look like they need a complement:")?;
        for (champion, lines) in &self.review {
            writeln!(out, "  {champion}: {}", lines.join("; "))?;
        }
        Ok(())
    }
}
