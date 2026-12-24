//! Champion archetype checks shared by the build, counter and team rules.

use gamedata::Champion;

pub fn has_archetype(champion: &Champion, archetypes: &[&str]) -> bool {
    champion.archetypes.iter().any(|a| archetypes.contains(&a.as_str()))
}
