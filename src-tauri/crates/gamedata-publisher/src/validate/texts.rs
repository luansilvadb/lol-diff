//! Texts that were there and are empty now: the sign of a locale file that came broken.

use gamedata::ChampionTexts;

use super::Database;

fn fields(text: &ChampionTexts) -> Vec<&str> {
    let mut fields = vec![&*text.name, &text.title, &text.blurb, &text.passive.name, &text.passive.description];
    for spell in &text.spells {
        fields.extend([&*spell.name, &spell.description, &spell.cost_type]);
    }
    fields
}

/// The champions with a text, in any language, that is empty now and was not.
pub(super) fn emptied(published: &Database, candidate: &Database) -> Vec<String> {
    let lost = |id: &str| {
        candidate.texts.iter().any(|(lang, texts)| {
            let before = published.texts.iter().find(|(known, _)| known == lang);
            let before = before.and_then(|(_, texts)| texts.champions.get(id));
            match (before, texts.champions.get(id)) {
                (Some(before), Some(after)) => {
                    fields(before).iter().zip(fields(after)).any(|(was, is)| !was.is_empty() && is.is_empty())
                }
                _ => false,
            }
        })
    };
    candidate.champions.iter().filter(|c| lost(&c.id)).map(|c| c.id.clone()).collect()
}
