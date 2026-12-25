//! Numbers no effect of the game could have.

use gamedata::gear::{Effect, On, Piece};
use gamedata::kit::{Factor, Formula, Stat};

use super::Finding;

// A champion in the middle of the game, so a formula on their stats gives a believable figure.
fn sample(formula: &Formula) -> f64 {
    formula.value(1, 18, &|factor| match factor {
        Factor::Stat(stat) => match stat.stat {
            Stat::CritChance | Stat::MissingHealthFraction | Stat::CurrentHealthFraction => 0.5,
            Stat::AttackSpeed | Stat::CritDamage => 1.5,
            Stat::MoveSpeed => 400.0,
            Stat::Health | Stat::CurrentHealth | Stat::MissingHealth | Stat::Mana => 1500.0,
            _ => 100.0,
        },
        _ => 1.0,
    })
}

fn amount(effect: &Effect) -> Option<(&'static str, f64, f64)> {
    Some(match effect {
        Effect::Hit(hit) | Effect::Adaptive(hit) | Effect::Shield { hit, .. } => {
            ("amount", sample(&hit.formula), 5000.0)
        }
        Effect::Boost(boost) => ("boost", sample(&boost.amount), 500.0),
        Effect::Grant(grant) => ("grant", sample(&grant.amount), 1500.0),
        Effect::Amplify(amplify) | Effect::Expose(amplify) => ("damage share", sample(&amplify.amount), 2.0),
        Effect::Grievous { amount, .. } => ("healing cut", *amount, 1.0),
        Effect::Execute { below } => ("execution threshold", sample(below), 0.5),
        _ => return None,
    })
}

pub fn pieces(subject: &str, pieces: &[Piece]) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut report = |piece: &Piece, what: String| {
        found.push(Finding::new(subject, format!("{}: {what}", piece.name)));
    };
    for piece in pieces {
        for effect in &piece.effects {
            if let Some((what, value, most)) = amount(effect) {
                // What is put on others may well take away: an attack speed slow is a boost below zero.
                let value = if piece.on == On::Owner { value } else { value.abs() };
                if !value.is_finite() || value <= 0.0 || value > most {
                    report(piece, format!("implausible {what} {value}"));
                }
            }
        }
        let cooldown = piece.cooldown.as_ref().map(sample);
        if cooldown.is_some_and(|s| !(0.0..=600.0).contains(&s)) {
            report(piece, format!("implausible cooldown {cooldown:?}"));
        }
        if piece.effects.is_empty() {
            report(piece, "a piece with no effect".to_string());
        }
    }
    found
}
