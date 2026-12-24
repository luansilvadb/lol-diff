//! The words each app language adds to the game's texts around the numbers it fills in.

use super::amount::{Scope, Stat};

pub struct Words {
    pub melee: &'static str,
    pub ranged: &'static str,
    pub by_level: &'static str,
    /// Between the first and the last value of a range.
    pub to: &'static str,
    pub cooldown: &'static str,
    pub level: &'static str,
    pub per_hundred: &'static str,
    pub decimal: &'static str,
    pub up_to_by: fn(&str, &str) -> String,
    /// A stat as it reads after a percentage ("of bonus Armor").
    pub of_stat: fn(Stat, Scope) -> String,
    /// A stat as it reads after "per 100".
    pub stat: fn(Stat, Scope) -> String,
}

fn english(stat: Stat, scope: Scope) -> String {
    let name = match stat {
        Stat::AbilityPower => "Ability Power",
        Stat::Armor => "Armor",
        Stat::AttackDamage => "Attack Damage",
        Stat::MagicResist => "Magic Resist",
        Stat::CritChance => "Critical Strike Chance",
        Stat::Health => "Health",
        Stat::Mana => "Mana",
        Stat::Lethality => "Lethality",
    };
    let before = match scope {
        Scope::Base => "base ",
        Scope::Bonus => "bonus ",
        Scope::Total if matches!(stat, Stat::Health | Stat::Mana) => "max ",
        Scope::Total => "",
    };
    format!("{before}{name}")
}

fn portuguese(stat: Stat, scope: Scope) -> String {
    let name = match stat {
        Stat::AbilityPower => "Poder de Habilidade",
        Stat::Armor => "Armadura",
        Stat::AttackDamage => "Dano de Ataque",
        Stat::MagicResist => "Resistência Mágica",
        Stat::CritChance => "Chance de Acerto Crítico",
        Stat::Health => "Vida",
        Stat::Mana => "Mana",
        Stat::Lethality => "Letalidade",
    };
    let after = match scope {
        Scope::Base => " base",
        Scope::Bonus => " adicional",
        Scope::Total if matches!(stat, Stat::Health | Stat::Mana) => " máxima",
        Scope::Total => "",
    };
    format!("{name}{after}")
}

const ENGLISH: Words = Words {
    melee: "melee",
    ranged: "ranged",
    by_level: "by level",
    to: "to",
    cooldown: "cooldown",
    level: "level",
    per_hundred: "per 100",
    decimal: ".",
    up_to_by: |most, stat| format!("up to {most} based on {stat}"),
    of_stat: |stat, scope| format!("of {}", english(stat, scope)),
    stat: english,
};

const PORTUGUESE: Words = Words {
    melee: "corpo a corpo",
    ranged: "à distância",
    by_level: "por nível",
    to: "a",
    cooldown: "recarga",
    level: "nível",
    per_hundred: "a cada 100 de",
    decimal: ",",
    up_to_by: |most, stat| format!("até {most} conforme a {stat}"),
    of_stat: |stat, scope| {
        let article = match stat {
            Stat::AbilityPower | Stat::AttackDamage => "do",
            _ => "da",
        };
        format!("{article} {}", portuguese(stat, scope))
    },
    stat: portuguese,
};

/// The words of an app language (`gamedata::DATA_LOCALES`).
pub fn words(lang: &str) -> &'static Words {
    if lang == "pt-BR" {
        &PORTUGUESE
    } else {
        &ENGLISH
    }
}
