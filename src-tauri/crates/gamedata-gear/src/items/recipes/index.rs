//! Effect name to recipe.

use super::*;
use crate::auto;

/// The recipe for an effect of this name, where one was written.
pub fn recipe(name: &str) -> Option<Recipe> {
    combat(name).or_else(|| support(name)).or_else(|| utility(name))
}

#[rustfmt::skip]
fn combat(name: &str) -> Option<Recipe> {
    Some(match name {
        "Spellblade" => spellblade::spellblade, "Quicken" => spellblade::quicken,
        "Sting" => on_hit::sting, "Icathian Bite" => on_hit::icathian_bite, "Fray" => on_hit::fray,
        "Wrath" => on_hit::wrath, "Seething Strike" => on_hit::seething_strike,
        "Juxtaposition" => on_hit::juxtaposition, "Shadow" => on_hit::fray,
        "Mist's Edge" => on_hit::mists_edge, "Clawing Shadows" => on_hit::clawing_shadows,
        "Rage" => on_hit::rage, "Bring It Down" => on_hit::bring_it_down, "Wind's Fury" => on_hit::winds_fury,
        "Ever Rising Moon" => burst::ever_rising_moon,
        "Sharpshooter" => energized::sharpshooter, "Bolt" => energized::bolt,
        "Electrospark" => energized::electrospark, "Electroshock" => energized::electroshock,
        "Firmament" => energized::firmament, "Practice Makes Lethal" => energized::practice_makes_lethal,
        "Flurry" => energized::flurry, "Shipwrecker" => energized::shipwrecker,
        "Cleave" => cleave::cleave, "Crescent" => cleave::crescent,
        "Ravenous Crescent" => cleave::crescent, "Heretical Cleave" => cleave::heretical_cleave,
        "Titanic Crescent" => cleave::titanic_crescent, "Breaking Shockwave" => cleave::breaking_shockwave,
        "Immolate" => cleave::immolate, "Desolate" => cleave::desolate, "Skipper" => cleave::skipper,
        "Boarding Party" => cleave::boarding_party,
        "Inflame" => burn::inflame, "Torment" => burn::torment, "Suffering" | "Madness" => burn::rising_damage,
        "Void Corruption" => burn::void_corruption, "Void Infusion" => burn::void_infusion,
        "Baleful Blaze" => burn::baleful_blaze,
        "Blackfire" => burn::blackfire, "Cinderbloom" => burn::cinderbloom, "Vile Decay" => burn::vile_decay,
        "Echo" => burst::echo, "Bullseye" => burst::bullseye, "Revved" => burst::revved,
        "Squall" => burst::squall, "Hatefog" => burst::hatefog,
        "Hypershot" => burst::hypershot, "Focus" => burst::focus, "Supersonic" => burst::supersonic,
        "Lightning Bolt" => burst::lightning_bolt, "Mana Made Real" => burst::mana_made_real,
        "Rimefrost" => burst::rimefrost, "Spelldance" => burst::spelldance,
        "Giant Slayer" => amps::giant_slayer, "Magnification" => amps::magnification,
        "Arcane Aim" => amps::arcane_aim, "Magical Opus" => amps::magical_opus, "Unmake" => amps::unmake,
        "Tyranny" => amps::tyranny, "Retribution" => amps::retribution,
        "The Claws that Catch" => amps::claws_that_catch, "Dragonforce" => amps::dragonforce,
        "Focused Will" => amps::focused_will, "Carve" => amps::carve, "Fervor" => amps::fervor,
        "Bitter Cold" => amps::bitter_cold, "Lightshield Strike" => amps::lightshield_strike,
        "Shield Reaver" => amps::shield_reaver, "Crack the Shell" => amps::crack_the_shell,
        "Night Vigil" | "Scorn" | "Hexcharged" | "Cryocombustion" => amps::ultimate_haste,
        "Opening Barrage" => amps::opening_barrage, "Transcendence" => amps::transcendence,
        "Death" => assassin::death, "Taxes" => assassin::taxes, "Flux" => assassin::flux,
        "Eminence" => assassin::eminence, "Shaped Charge" => assassin::shaped_charge,
        "Sabotage" => assassin::sabotage, "Nightstalker" => assassin::nightstalker,
        "Blackout" => assassin::blackout, "Haunt" => assassin::haunt, "Wraith Step" => assassin::wraith_step,
        "Famine" => assassin::famine, "Feast" => assassin::feast,
        "Wraithcaller" => assassin::wraithcaller, "Accursed Demise" => assassin::accursed_demise,
        // Read from their sentences, which were checked to say all they do.
        "Infinity" | "The Spring Court" | "Pact of Mania" | "Spectral Severance" => auto::told,
        "Grievous Wounds" | "Hackshorn" => wounds::grievous_wounds,
        _ => return None,
    })
}

#[rustfmt::skip]
fn support(name: &str) -> Option<Recipe> {
    Some(match name {
        "Thorns" => defense::thorns, "Rock Solid" => defense::rock_solid, "Plating" => defense::plating,
        "Resilience" => defense::resilience, "Humility" => defense::humility,
        "Winter's Caress" => defense::winters_caress, "Voidborn Resilience" => defense::voidborn_resilience,
        "Steadfast" => defense::steadfast, "Boundless Vitality" => defense::boundless_vitality,
        "Magebane" => defense::magebane, "Annul" => defense::annul, "Time Stop" => defense::time_stop,
        "Quicksilver" => defense::quicksilver, "Activate" => defense::activate_quicksilver,
        "Lifeline" => lifeline::lifeline, "Rebirth" => lifeline::rebirth, "Ignore Pain" => lifeline::ignore_pain,
        "Defy" => lifeline::defy, "Ichorshield" => lifeline::ichorshield, "Everlasting" => lifeline::everlasting,
        "Anguish" => tank::anguish, "Colossal Consumption" => tank::colossal_consumption,
        "Goliath" => tank::goliath, "Warmog's Heart" => tank::warmogs_heart,
        "Warmog's Vitality" => tank::warmogs_vitality, "Timeless" => tank::timeless,
        "Eternity" => tank::eternity, "Inspiring Speech" => tank::inspiring_speech,
        "Frostfire Tempest" => tank::frostfire_tempest, "Sacrifice" => tank::sacrifice,
        "Sanctify" => enchanter::sanctify, "Starlit Grace" => enchanter::starlit_grace,
        "Soul Siphon" => enchanter::soul_siphon, "Rapids" => enchanter::rapids, "Fanfare" => enchanter::fanfare,
        "Intervention" => enchanter::intervention, "Purify" => enchanter::purify,
        "Devotion" => enchanter::devotion, "First Light" => enchanter::first_light,
        "Life from Death" => enchanter::life_from_death, "Overdrive" => enchanter::overdrive,
        "Control" => enchanter::control, "Command" => enchanter::command,
        _ => return None,
    })
}

#[rustfmt::skip]
fn utility(name: &str) -> Option<Recipe> {
    Some(match name {
        "Manaflow" => mana::manaflow, "Awe" => mana::awe, "Harmony" => mana::harmony, "Shock" => mana::shock,
        "Consonance" => mana::consonance, "Enlighten" => mana::enlighten,
        "Support Quest" => quest::support_quest, "Shared Riches" => quest::shared_riches,
        "Upgrade" | "Pledge" => other_utility, "Blessing of the Mountain" => quest::blessing_of_the_mountain,
        "Dream Maker" => quest::dream_maker, "Void Explosion" => quest::void_explosion,
        "Going Sledding" => quest::going_sledding,
        "Helping Hand" => starter::helping_hand, "Drain" => starter::drain,
        "Enduring Focus" => starter::enduring_focus, "Reap" => starter::reap, "Glory" => starter::glory,
        "Recovery" => starter::recovery, "Undaunted" => starter::undaunted,
        "Ionian Insight" => boots::ionian_insight, "Noxian Haste" => boots::noxian_haste,
        "Fleetfooted" | "Unsinkable" => boots::slow_resist, "Noxian Fervor" => boots::noxian_fervor,
        "Slay" => boots::slay,
        "Now and Forever" => boots::now_and_forever, "Noxian Endurance" => boots::noxian_endurance,
        "Noxian Persistence" => boots::noxian_persistence, "Spectral Waltz" => spectral_waltz,
        "Jungle Companions" => jungle::companions,
        "Active - Consume" => consumable::novelty, "Consume" => consume, "Active" => active,
        "Energized" | "Galvanize" | "Stormraider" | "ACTIVE" => announced,
        _ => return None,
    })
}

/// What a sheet's record gives that no heading names, by item.
pub fn unnamed(item: &str) -> Option<Recipe> {
    match item {
        "Gunmetal Greaves" => Some(boots::gunmetal),
        "Doran's Bow" => Some(starter::health_on_hit),
        _ => None,
    }
}

fn spectral_waltz(r: &crate::make::Reader, out: &mut crate::make::Out) -> crate::make::Read<()> {
    out.utility(gamedata::gear::UtilityKind::Mobility, r.name, None);
    Ok(())
}
