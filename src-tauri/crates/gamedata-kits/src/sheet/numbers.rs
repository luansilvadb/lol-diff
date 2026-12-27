//! An ability's plain numbers. The game's lists do not all start alike: cooldowns and data values
//! begin at rank 0 (not learned), costs at rank 1.

use gamedata::kit::{Channel, Charge, Charges, CooldownByAttackSpeed, Resource};
use serde_json::Value as Json;

use crate::formula::algebra::{collapse, round};
use crate::game::{Records, Spell};

/// Ranges this long are the game's "anywhere".
const GLOBAL: f64 = 20_000.0;

/// The values from rank 1 to `ranks` of a list that starts `first` places in; empty when all 0.
pub fn by_rank(list: &[f64], first: usize, ranks: u8) -> Vec<f64> {
    let Some(last) = list.last().copied() else {
        return Vec::new();
    };
    let values = (0..usize::from(ranks)).map(|i| list.get(first + i).copied().unwrap_or(last));
    let values = collapse(values.collect());
    if values.iter().all(|v| *v == 0.0) {
        Vec::new()
    } else {
        values
    }
}

fn cooldown_list(spell: &Spell) -> Vec<f64> {
    spell.current("Cooldown", "cooldownTime")
}

// What the game takes for a spell whose record names no cooldown (Lux Q, Morgana Q, Nami W).
pub const UNSAID_COOLDOWN: f64 = 10.0;

// Where the script keeps the cooldown of a record that says 0 (Tahm Kench R, Veigar W, Talon E).
const SCRIPTED_COOLDOWNS: [&str; 4] = ["DataCooldown", "BaseCooldown", "DisplayCD", "Cooldown"];

pub fn cooldown(spell: Spell, ranks: u8) -> Vec<f64> {
    let listed = cooldown_list(&spell);
    let listed = if listed.is_empty() { vec![UNSAID_COOLDOWN] } else { listed };
    let found = by_rank(&listed, 1, ranks);
    if !found.is_empty() {
        return found;
    }
    let scripted = SCRIPTED_COOLDOWNS.iter().find_map(|name| spell.data(name));
    scripted.map(|raw| by_rank(&raw, 1, ranks)).unwrap_or_default()
}

/// Some abilities keep their cooldown in a data value and let the script apply it.
pub fn faked_cooldown(family: &[Spell], ranks: u8) -> Vec<f64> {
    let mut found = family.iter().filter_map(|spell| spell.data("FakedCooldown"));
    found.next().map(|raw| by_rank(&raw, 1, ranks)).unwrap_or_default()
}

pub fn cost(records: &Records, spell: Spell, ranks: u8, cost_text: &str) -> (Vec<f64>, Resource) {
    let cost = by_rank(&spell.current("manaValues", "mana"), 0, ranks);
    let text = cost_text.to_lowercase();
    // Where it takes both, the list is of the other one.
    if text.contains("health") && !text.contains("mana") {
        return (cost, Resource::Health);
    }
    if cost.is_empty() {
        return (cost, Resource::None);
    }
    let kind = records.root.get("primaryAbilityResource").and_then(|r| r.get("arType"));
    let resource = match kind.and_then(Json::as_u64).unwrap_or(0) {
        0 => Resource::Mana,
        1 => Resource::Energy,
        _ => Resource::Other,
    };
    (cost, resource)
}

pub fn cast_time(spell: Spell) -> f64 {
    // Some records hold a negative time, which only offsets the animation.
    round(spell.number("mCastTime").or_else(|| spell.number("spellCastTime")).unwrap_or(0.0).max(0.0))
}

/// Seconds until something the player holds is at its most. `text` has to say that it is time, not the
/// way gone meanwhile, that makes it grow.
pub fn charge(spell: Spell, text: &str) -> Option<Charge> {
    let says = |name: &str| spell.field(name).and_then(Json::as_bool).unwrap_or(false);
    let second = |name: &str| spell.list(name).get(1).copied().filter(|value| *value > 0.0);
    let reach = second("mCastRangeGrowthMax").map(round);
    // "The range increases with time charged" says it only where the record has a range that grows.
    let by_time = lazy_regex::regex!(r"(?i)\bcharge (?:time|duration)\b").is_match(text)
        || (reach.is_some() && lazy_regex::regex!(r"(?i)\btime charged\b").is_match(text));
    let channel = second("mChannelDuration").filter(|_| says("mUseChargeChanneling") && by_time)?;
    // The most may be reached before the hold has to end.
    let seconds = second("mCastRangeGrowthDuration").map_or(channel, |growth| growth.min(channel));
    Some(Charge { seconds: round(seconds), walks: says("mCanMoveWhileChanneling"), reach, amplifies: None })
}

/// A channel that holds the champion in place or that a stun ends, as the record says.
pub fn channel(spell: Spell) -> Option<Channel> {
    spell.list("mChannelDuration").get(1).filter(|seconds| **seconds > 0.0)?;
    let says = |name: &str, unsaid: bool| spell.field(name).and_then(Json::as_bool).unwrap_or(unsaid);
    let walks = says("mCanMoveWhileChanneling", false);
    let breaks = says("mChannelIsInterruptedByDisables", true);
    (breaks || !walks).then_some(Channel { walks, breaks, after: None })
}

/// What the game takes for a spell whose record names no range (Garen R, Sett R, Sylas W): no record
/// of any champion ever writes this one.
const UNSAID_RANGE: f64 = 400.0;

/// The reach of a spell whose record leaves it out: that of its cone, where it opens one.
pub fn unsaid_range(spell: Spell) -> Option<f64> {
    let named = ["castRange", "castRangeValues", "castRangeDisplayOverride"];
    if named.iter().any(|field| spell.field(field).is_some()) {
        return None;
    }
    let cone = || (spell.targeting() == Some("Cone")).then(|| spell.number("castConeDistance")).flatten();
    Some(cone().unwrap_or(UNSAID_RANGE))
}

/// The reach shown to the player, unless that is there only to show none.
pub fn range(spell: Spell) -> Option<f64> {
    let first = |list: Vec<f64>| list.get(1).or(list.first()).copied().filter(|range| *range > 1.0);
    let shown = first(spell.list("castRangeDisplayOverride"));
    let range = shown.or_else(|| first(spell.current("castRangeValues", "castRange")))?;
    (range < GLOBAL).then(|| round(range))
}

fn flight(spell: &Spell) -> Option<f64> {
    let movement = spell.field("mMissileSpec")?.get("movementComponent")?;
    let speed = movement.get("mSpeed").or_else(|| movement.get("mInitialSpeed"))?;
    speed.as_f64()
}

/// Of the first record that flies, else the speed the cast declares.
pub fn missile_speed(family: &[Spell]) -> Option<f64> {
    // The game writes 20 for "no missile" and a billion for "instant".
    let real = |speed: &f64| (100.0..GLOBAL).contains(speed);
    let declared = || family.first()?.number("missileSpeed").filter(real);
    family.iter().find_map(|spell| flight(spell).filter(real)).or_else(declared).map(round)
}

/// How an ability refills: what it waits, what it holds and how that grows with the rank.
pub struct Ammunition {
    pub cooldown: Vec<f64>,
    pub charges: Option<Charges>,
    pub by_rank: Vec<u8>,
}

pub fn ammunition(spell: Spell, ranks: u8, cooldown: Vec<f64>) -> Ammunition {
    let mut held = by_rank(&spell.list("mMaxAmmo"), 1, ranks);
    if held.is_empty() && spell.has_tag("Trait_Ammo") {
        // Some keep the count in a data value only (Taric Q).
        held = spell.data("MaxCharges").map(|raw| by_rank(&raw, 1, ranks)).unwrap_or_default();
    }
    let max = held.iter().copied().fold(0.0, f64::max);
    let recharge = by_rank(&spell.list("mAmmoRechargeTime"), 1, ranks);
    // A counter the game hides holds nothing: its recharge is the real timer behind a token
    // cooldown (Rengar's quarter of a second), where there is one.
    if spell.field("mAmmoCountHiddenInUI").and_then(Json::as_bool).unwrap_or(false) && !recharge.is_empty() {
        let token = cooldown.iter().all(|c| *c <= 1.0);
        let cooldown = if token { recharge } else { cooldown };
        return Ammunition { cooldown, charges: None, by_rank: Vec::new() };
    }
    let stored = max > 1.0 || spell.has_tag("Trait_Ammo");
    let charges = (stored && max >= 1.0 && !recharge.is_empty()).then_some(Charges { max: max as u8, recharge });
    let by_rank = match charges.is_some() && held.len() > 1 {
        true => held.iter().map(|h| *h as u8).collect(),
        false => Vec::new(),
    };
    Ammunition { cooldown, charges, by_rank }
}

/// Where bonus attack speed also shortens the cooldown, the data says by how much.
pub fn by_attack_speed(spell: Spell) -> Option<CooldownByAttackSpeed> {
    let ends = |suffix: &str| {
        let name = spell.data_names().find(|n| n.to_ascii_lowercase().ends_with(suffix))?;
        spell.data(name)?.get(1).copied().map(round)
    };
    Some(CooldownByAttackSpeed { per_bonus: ends("attackspeedcdpercent")?, at_most: ends("attackspeedcdmax")? })
}
