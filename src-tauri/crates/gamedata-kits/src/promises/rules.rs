//! The words that make each promise, and those in the same sentence that take it back.

use lazy_regex::{regex, Regex};

use super::Promise;

pub(super) type Rule = (Promise, &'static Regex, Option<&'static Regex>);

// The words that promise, and those in the same sentence that take the promise back.
fn damage_and_health() -> [Rule; 5] {
    let dealt = regex!(r"reduc|less |resist|immune|shield against|stored|takes? (?:\d+% )?(?:increased|more)");
    [
        (Promise::Physical, regex!(r"\bphysical damage\b"), Some(dealt)),
        (Promise::Magic, regex!(r"\bmagic damage\b"), Some(dealt)),
        (Promise::TrueDamage, regex!(r"\btrue damage\b"), Some(dealt)),
        (
            Promise::Heal,
            regex!(r"\b(?:heals?|healing|regenerat\w+)\b|\brestor\w+ [^.]{0,30}\bhealth\b"),
            Some(regex!(
                r"(?:reduc\w+|cuts?) [^.]{0,20}healing|healing (?:received|reduction|and shield|power)|shield(?:ing)? power|increased healing|healing (?:is )?increased|grievous|minion|monster"
            )),
        ),
        (
            Promise::Shield,
            regex!(
                r"\b(?:gains?|gaining|grants?|granting)\b[^.]{0,50}\bshield\b|\bshields? (?:himself|herself|itself|themself|themselves|them|an ally|ally|allies|all|allied|nearby|and)\b|\ba shield\b"
            ),
            Some(regex!(
                r"(?:reduc\w+|break\w*|destroy\w*|steal\w*) [^.]{0,30}shield|shield (?:reduction|power)|spell shield"
            )),
        ),
    ]
}

fn controls() -> [Rule; 9] {
    let immune = regex!(r"immun|cleans|remov|resist|unstoppable|cannot be|can't be");
    [
        (
            Promise::Slow,
            regex!(r"\bslow(?:s|ed|ing)?\b"),
            Some(regex!(
                r"immun|cleans|remov|slow resist|cannot be|already slowed|against slowed|breaking free|free of|but is slowed"
            )),
        ),
        (Promise::Stun, regex!(r"\bstun(?:s|ned|ning)?\b"), Some(immune)),
        (Promise::Root, regex!(r"\b(?:root(?:s|ed|ing)?|snar(?:e|es|ed|ing))\b"), Some(immune)),
        (
            Promise::Airborne,
            regex!(
                r"\bknock(?:s|ed|ing)?(?: \w+)? (?:up|back|aside|down|away)\b|\bknock(?:ing)?[ -]?(?:up|back)\b|\bairborne\b|\bpull(?:s|ed|ing)? (?:them|enemies|the|all|champions)\b"
            ),
            Some(regex!(r"immun|cleans|remov|resist|unstoppable|cannot be|can't be|non-champion")),
        ),
        (Promise::Fear, regex!(r"\b(?:fear(?:s|ed|ing)?|flee(?:s|ing)?|terrif\w+)\b"), Some(immune)),
        (Promise::Charm, regex!(r"\bcharm(?:s|ed|ing)?\b"), Some(immune)),
        (Promise::Taunt, regex!(r"\btaunt(?:s|ed|ing)?\b"), Some(immune)),
        (Promise::Silence, regex!(r"\bsilenc(?:e|es|ed|ing)\b"), Some(immune)),
        (Promise::Suppress, regex!(r"\bsuppress(?:es|ed|ing)?\b"), Some(immune)),
    ]
}

fn mechanics() -> [Rule; 9] {
    [
        (Promise::Sleep, regex!(r"\b(?:sleep(?:s|ing)?|drows\w+|asleep)\b"), None),
        (Promise::Execute, regex!(r"\bexecut\w+|\binstantly kill"), None),
        (
            Promise::Refund,
            regex!(
                r"\brefund\w*[^.]{0,30}\bcooldown|\breset(?:s|ting)?\b[^.]{0,40}\bcooldown|\bcooldown\b[^.]{0,30}\b(?:is |be )?(?:reduced|refunded|reset)|\breduc\w+ [^.]{0,40}\bcooldown|\brefund\w* [^.]{0,20}\bof (?:its|the) cooldown"
            ),
            None,
        ),
        (
            Promise::Stacks,
            regex!(r"\b(?:stacks? up to|stacking up to|per stack|for each stack|permanently (?:gain|increas)\w*)\b"),
            None,
        ),
        (
            Promise::Recast,
            regex!(
                r"\brecast\b|\bcast (?:this ability |it )?again\b|\bcan be (?:re)?cast (?:twice|again|a second)|\b(?:activate|use) (?:it |this ability )?again\b"
            ),
            None,
        ),
        (
            Promise::Amplify,
            regex!(
                r"\b(?:increased|bonus|more|extra) damage (?:against|to|if|when|from)\b|\btakes? [^.]{0,15}(?:increased|more) damage\b|\bamplif\w+ [^.]{0,20}damage|\bdeals? [^.]{0,15}increased damage\b"
            ),
            None,
        ),
        (
            Promise::Penetration,
            regex!(
                r"\b(?:armor|magic|lethality)[^.]{0,20}penetration\b|\blethality\b|\breduc\w+ [^.]{0,25}(?:armor|magic resist)\b|\bignor\w+ [^.]{0,30}(?:armor|magic resist)|\bshred\w*\b"
            ),
            None,
        ),
        (
            Promise::Restore,
            regex!(
                r"\b(?:restor\w+|refund\w*|regain\w*|recover\w*)\b[^.]{0,40}\b(?:mana|energy)\b|\bgains? [^.]{0,20}\benergy\b"
            ),
            None,
        ),
        (Promise::Revive, regex!(r"\b(?:reviv\w+|resurrect\w*|reincarnat\w+)\b"), None),
    ]
}

fn standing() -> [Rule; 8] {
    let gain = regex!(r"slow|reduc|steal|enemy's|their (?:move|attack) speed");
    [
        (Promise::Untargetable, regex!(r"\buntargetable\b"), None),
        (Promise::Invulnerable, regex!(r"\b(?:invulnerab\w+|stasis|cannot die|immune to (?:all )?damage)\b"), None),
        (
            Promise::MoveSpeed,
            regex!(r"\b(?:gains?|gaining|grants?|granting|bonus|increased)\b[^.]{0,50}\b(?:move|movement) speed\b"),
            Some(gain),
        ),
        (
            Promise::AttackSpeed,
            regex!(r"\b(?:gains?|gaining|grants?|granting|bonus|increased)\b[^.]{0,50}\battack speed\b"),
            Some(gain),
        ),
        (
            Promise::Resists,
            regex!(r"\b(?:gains?|gaining|grants?|granting)\b[^.]{0,40}\b(?:armor|magic resist(?:ance)?)\b"),
            Some(regex!(r"penetration|reduc|shred|steal")),
        ),
        (
            Promise::Reduction,
            regex!(
                r"\bdamage reduction\b|\breduc\w+ [^.]{0,30}damage (?:taken|received|from)|\btakes? [^.]{0,15}(?:less|reduced) damage\b|\breduc\w+ (?:all )?(?:incoming )?damage\b"
            ),
            None,
        ),
        (
            Promise::Splash,
            regex!(
                r"\b(?:nearby|surrounding|adjacent) (?:enemies|champions|units)\b|\benemies (?:behind|nearby|around|near)\b|\baround (?:the|that|his|her|its|their) (?:target|enemy)\b"
            ),
            None,
        ),
        (
            Promise::Allies,
            regex!(r"\b(?:ally|allies|allied champions?)\b"),
            Some(regex!(r"(?:allied|ally) (?:turret|tower)|minion|their ally|target ally, enemy")),
        ),
    ]
}

// Some words only promise with an effect beside them: a recast may do no more than end the ability.
pub(super) fn needs(promise: Promise) -> Option<&'static Regex> {
    matches!(promise, Promise::Recast | Promise::Splash).then(|| -> &'static Regex {
        regex!(r"\b(?:deal\w*|damag\w+|knock\w+|stun\w*|slow\w*|root\w*|shield\w*|heal\w*|fear\w*|take)\b")
    })
}

pub(super) fn all() -> Vec<Rule> {
    damage_and_health().into_iter().chain(controls()).chain(mechanics()).chain(standing()).collect()
}
