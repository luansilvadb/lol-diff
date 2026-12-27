//! The rune's internal name (`mPerkName`) to recipe.

use super::*;
use crate::make::Recipe;

/// The items whose numbers a rune's recipe reads.
pub fn borrows(script: &str) -> &'static [u32] {
    match script {
        // Triple Tonic hands out the elixirs of Avarice and Force.
        "PerfectTiming" => &[2151, 2152],
        _ => &[],
    }
}

#[rustfmt::skip]
pub fn recipe(script: &str) -> Option<Recipe> {
    Some(match script {
        "Electrocute" => domination::electrocute, "DarkHarvest" => domination::dark_harvest,
        "HailOfBlades" => domination::hail_of_blades, "CheapShot" => domination::cheap_shot,
        "TasteOfBlood" => domination::taste_of_blood, "SuddenImpact" => domination::sudden_impact,
        "SixthSense" => domination::sixth_sense, "GrislyMementos" => domination::grisly_mementos,
        "DeepWard" => domination::deep_ward, "TreasureHunter" => domination::treasure_hunter,
        "RelentlessHunter" => domination::relentless_hunter,
        "UltimateHunter" => domination::ultimate_hunter,
        "GlacialAugment" => inspiration::glacial_augment, "UnsealedSpellbook" => inspiration::spellbook,
        "FirstStrike" => inspiration::first_strike, "HextechFlashtraption" => inspiration::hexflash,
        "MagicalFootwear" => inspiration::footwear, "CashBack" => inspiration::cash_back,
        "PerfectTiming" => inspiration::triple_tonic, "TimeWarpTonic" => inspiration::time_warp_tonic,
        "BiscuitDelivery" => inspiration::biscuits, "CosmicInsight" => inspiration::cosmic_insight,
        "ApproachVelocity" => inspiration::approach_velocity,
        "JackOfAllTrades" => inspiration::jack_of_all_trades, "Kleptomancy" => inspiration::kleptomancy,
        "PressTheAttack" => precision::press_the_attack, "LethalTempo" => precision::lethal_tempo,
        "FleetFootwork" => precision::fleet_footwork, "Conqueror" => precision::conqueror,
        "AbsorbLife" => precision_minor::absorb_life, "Triumph" => precision_minor::triumph,
        "PresenceOfMind" => precision_minor::presence_of_mind,
        "LegendAlacrity" => precision_minor::alacrity, "LegendHaste" => precision_minor::haste,
        "LegendBloodline" => precision_minor::bloodline, "CoupDeGrace" => precision_minor::coup_de_grace,
        "CutDown" => precision_minor::cut_down, "LastStand" => precision_minor::last_stand,
        "GraspOfTheUndying" => resolve::grasp, "Aftershock" => resolve::aftershock,
        "Guardian" => resolve::guardian,
        "Demolish" => resolve_minor::demolish, "FontOfLife" => resolve_minor::font_of_life,
        "ShieldBash" => resolve_minor::shield_bash, "Conditioning" => resolve_minor::conditioning,
        "SecondWind" => resolve_minor::second_wind, "BonePlating" => resolve_minor::bone_plating,
        "Overgrowth" => resolve_minor::overgrowth, "Revitalize" => resolve_minor::revitalize,
        "Unflinching" => resolve_minor::unflinching, "Titanborn" => titanborn::titanborn,
        "SummonAery" => sorcery::aery, "ArcaneComet" => sorcery::comet,
        "PhaseRush" => sorcery::phase_rush, "DeathfireTouch" => sorcery::deathfire_touch,
        "NullifyingOrb" => sorcery_minor::axiom_arcanist, "ManaflowBand" => sorcery_minor::manaflow,
        "NimbusCloak" => sorcery_minor::nimbus_cloak, "Transcendence" => sorcery_minor::transcendence,
        "Celerity" => sorcery_minor::celerity, "AbsoluteFocus" => sorcery_minor::absolute_focus,
        "Scorch" => sorcery_minor::scorch, "Waterwalking" => sorcery_minor::waterwalking,
        "GatheringStorm" => sorcery_minor::gathering_storm,
        _ => return None,
    })
}
