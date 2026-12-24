//! Data: curated champion briefs and the keystones that have tips.

/// Champion id -> translation key of a hand-written brief, for kits the rules describe poorly.
pub static BRIEFS: &[(&str, &str)] = &[
    ("Yuumi", "brief.champ.Yuumi"),
    ("Kalista", "brief.champ.Kalista"),
    ("Teemo", "brief.champ.Teemo"),
    ("Sylas", "brief.champ.Sylas"),
    ("Singed", "brief.champ.Singed"),
];

/// Data Dragon rune keys; each K needs rune.use.K and rune.watch.K in every lang file.
pub static KEYSTONE_TIPS: &[&str] = &[
    "Electrocute", "DarkHarvest", "HailOfBlades",
    "GlacialAugment", "UnsealedSpellbook", "FirstStrike",
    "PressTheAttack", "LethalTempo", "FleetFootwork", "Conqueror",
    "GraspOfTheUndying", "Aftershock", "Guardian",
    "SummonAery", "ArcaneComet", "PhaseRush", "DeathfireTouch",
];
