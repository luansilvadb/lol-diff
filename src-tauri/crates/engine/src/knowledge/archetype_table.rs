//! Data: archetype rock-paper-scissors, the archetypes each one tends to beat.

pub static ARCH_BEATS: &[(&str, &[&str])] = &[
    ("ASSASSIN", &["ARTILLERY", "MARKSMAN", "ENCHANTER", "BURST"]),
    ("DIVER", &["MARKSMAN", "ARTILLERY", "ENCHANTER"]),
    ("JUGGERNAUT", &["DIVER", "SKIRMISHER", "VANGUARD"]),
    ("SKIRMISHER", &["JUGGERNAUT", "VANGUARD", "WARDEN", "TANK"]),
    ("VANGUARD", &["ENCHANTER", "ARTILLERY", "MARKSMAN"]),
    ("WARDEN", &["DIVER", "ASSASSIN"]),
    ("CATCHER", &["ENCHANTER", "MARKSMAN", "ARTILLERY"]),
    ("ENCHANTER", &["WARDEN"]),
    ("ARTILLERY", &["JUGGERNAUT", "VANGUARD", "WARDEN", "ENCHANTER"]),
    ("BATTLEMAGE", &["JUGGERNAUT", "SKIRMISHER", "TANK"]),
    ("BURST", &["ASSASSIN", "DIVER", "SKIRMISHER"]),
    ("MARKSMAN", &["JUGGERNAUT", "TANK", "VANGUARD"]),
    ("SPECIALIST", &[]),
];
