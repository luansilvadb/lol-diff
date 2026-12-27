//! What a sentence says of the numbers in it that their tags do not: how often, for how long, a
//! share of what, and which two are the ends of one range.

use lazy_regex::{regex, Captures};

use super::{told, Shown};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Links {
    /// "Every @N@ Attacks": how many it takes.
    pub every: Option<Shown>,
    /// Healing for a share of the damage just dealt.
    pub of_damage: Vec<Shown>,
    /// The two ends of what grows with the owner's missing health.
    pub ranges: Vec<(Shown, Shown)>,
    /// How long the move speed of the text lasts.
    pub speed_lasts: Option<Shown>,
    /// How much it slows, and for how long.
    pub slow: Option<(Shown, Shown)>,
}

impl Links {
    pub fn of(text: &str) -> Self {
        let text = told(text);
        let one = |found: &Option<Captures>, at: usize| {
            let found = found.as_ref()?;
            Some(Shown::new(found.get(at)?.as_str(), found.get(at + 1).map_or("", |m| m.as_str())))
        };
        let every = regex!(r"(?i)\bevery @([^@\s]+)@()(?: basic)? (?:on-hits?|attacks?)\b").captures(&text);
        let speed = regex!(r"(?i)move speed(?: [a-z]+){0,3} for @([^@\s]+)@() ?s").captures(&text);
        let slow = regex!(r"(?i)\bslow(?:s|ing)?(?: [a-z]+)? by @([^@\s]+)@(%?) for @([^@\s]+)@() ?s").captures(&text);
        let strength = one(&slow, 1);
        let of_damage = regex!(r"(?i)\b(?:heal\w*|restor\w*)[^.@]*@([^@\s]+)@(%?) of (?:the|that) damage\b");
        let with_missing = regex!(r"(?i)based on your missing health").is_match(&text);
        let range = regex!(r"(?i)\bfrom @([^@\s]+)@(%?) to @([^@\s]+)@(%?)");
        let part = |found: &Captures, at: usize| Shown::new(&found[at], &found[at + 1]);
        Self {
            every: one(&every, 1),
            of_damage: of_damage.captures_iter(&text).map(|found| part(&found, 1)).collect(),
            ranges: range
                .captures_iter(&text)
                .filter(|_| with_missing)
                .map(|found| (part(&found, 1), part(&found, 3)))
                .collect(),
            speed_lasts: one(&speed, 1),
            slow: strength.zip(one(&slow, 3)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(shown: &[Shown]) -> Vec<String> {
        shown.iter().map(Shown::name).collect()
    }

    #[test]
    fn a_strike_every_few_hits_that_heals_off_its_damage() {
        let links = Links::of(
            "Every @Hits@ %i:OnHit% <OnHit>On-Hits</OnHit> against one target, <keyword>slowing</keyword> them by \
             @Slow*100@% for @Lasts@ second, dealing <magicDamage>@Hurt@ magic damage</magicDamage>, and healing you \
             for <healing>@Ratio@ of the damage</healing>.",
        );
        assert_eq!(links.every.map(|every| every.name()), Some("hits".to_string()));
        assert_eq!(names(&links.of_damage), ["ratio"]);
        let (slow, lasts) = links.slow.expect("a slow");
        assert_eq!((slow, lasts.name()), (Shown::new("Slow*100", "%"), "lasts".to_string()));
    }

    #[test]
    fn two_ends_are_one_range_only_where_missing_health_moves_it() {
        let text = "deal <magicDamage>from @A@ to @B@ magic damage</magicDamage> and grant <speed>from @C*100@% to \
                    @D*100@% bonus Move Speed</speed> for @E@ seconds based on<scaleHealth> your missing Health";
        let links = Links::of(text);
        assert_eq!(links.ranges.len(), 2);
        assert_eq!(links.speed_lasts.map(|lasts| lasts.name()), Some("e".to_string()));
        assert!(Links::of("deal from @A@ to @B@ damage based on level").ranges.is_empty());
    }
}
