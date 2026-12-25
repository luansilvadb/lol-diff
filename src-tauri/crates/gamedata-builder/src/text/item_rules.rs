//! The item texts carry no numbers for most effects, so a rule only says which kind of effect an
//! item has; what the kind is worth is the engine's knowledge (crates/engine/src/builds/item_effects.rs).

use lazy_regex::{regex, Regex};

pub(super) fn item_rules() -> [(&'static str, &'static Regex); 21] {
    [
        ("grievous", regex!(r"(?-u)Grievous Wounds|Wounds</keyword>|% Wounds"i)),
        ("stasis", regex!(r"(?-u)Stasis"i)),
        ("lifeline", regex!(r"(?-u)Lifeline"i)),
        ("revive", regex!(r"(?-u)Rebirth|revive|resurrect"i)),
        ("spellshield", regex!(r"(?-u)Spell ?Shield|Annul"i)),
        // "cleanse" alone also names Death's Dance removing its own stored damage.
        (
            "cleanse",
            regex!(r"(?-u)Remov\w* all crowd control|Quicksilver|remov\w* (?u:[^\n\r\x{2028}\x{2029}]){0,40}(crowd control|debuffs)"i),
        ),
        (
            "antiAttackSpeed",
            regex!(r"(?-u)Attack Speed of|reduc\w* (?u:[^\n\r\x{2028}\x{2029}]){0,40}Attack Speed|Winter's Caress|Rock Solid"i),
        ),
        // Not every text about critical strikes: only taking less damage from them.
        ("antiCrit", regex!(r"(?-u)less damage from Critical Strikes|reduc\w* (?u:[^\n\r\x{2028}\x{2029}]){0,40}Critical Strike"i)),
        ("thorns", regex!(r"(?-u)Thorns|reflect"i)),
        ("antiShield", regex!(r"(?-u)Shield Reaver|reduc\w* (?u:[^\n\r\x{2028}\x{2029}]){0,20}shield"i)),
        (
            "maxHpDamage",
            regex!(
                r"(?-u)(maximum|max|current|bonus) Health (as )?(bonus )?(physical |magic )?damage|of (the target's|enemy's|their) (maximum|max|current) Health|based on their bonus Health"i
            ),
        ),
        (
            "blockAttacks",
            regex!(r"(?-u)damage taken from Attacks|reduce\w* (?u:[^\n\r\x{2028}\x{2029}]){0,30}damage from (basic )?Attacks"i),
        ),
        // The <shield> tag marks a shield the owner gains (Serpent's Fang only names enemy shields).
        ("shieldSelf", regex!(r"(?-u)<shield>"i)),
        ("slowOnHit", regex!(r"(?-u)Slow"i)),
        ("armorShred", regex!(r"(?-u)reduc\w* (?u:[^\n\r\x{2028}\x{2029}]){0,30}(Armor|Magic Resist)"i)),
        ("onHitDamage", regex!(r"(?-u)damage(?u:[^.]){0,80}On-Hit"i)),
        ("burn", regex!(r"(?-u)\bburn|damage</\w+> per second"i)),
        ("spellblade", regex!(r"(?-u)<passive>Spellblade</passive>"i)),
        ("apMultiplier", regex!(r"(?-u)Ability Power by [0-9]+%"i)),
        ("healSelf", regex!(r"(?-u)<healing>"i)),
        ("damageAmp", regex!(r"(?-u)[0-9]+% (bonus|increased) damage"i)),
    ]
}
