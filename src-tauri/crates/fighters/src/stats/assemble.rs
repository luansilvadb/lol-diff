use combat::Stats;
use gamedata::gear::GearStat as G;

use super::{Bag, Body, CritRule};

const CRIT_DAMAGE: f64 = 2.0;

/// The attributes `body` has with everything in `bag`, under the game's own limits.
pub(super) fn assemble(body: &Body, crit: &CritRule, bag: &Bag) -> Stats {
    let get = |stat| bag.get(stat);
    let bonus_attack_speed = body.level_attack_speed + get(G::AttackSpeed);
    let attack_speed = body.base_attack_speed + body.attack_speed_ratio * bonus_attack_speed;
    let regen = |base: f64, more: G, flat: G| base * (1.0 + get(more)) + 5.0 * get(flat);
    let of_mana = |amount: f64| if body.uses_mana { amount } else { 0.0 };
    Stats {
        health: body.health + get(G::Health),
        armor: body.armor + get(G::Armor),
        magic_resist: body.magic_resist + get(G::MagicResist),
        base_attack_damage: body.attack_damage,
        bonus_attack_damage: get(G::AttackDamage),
        ability_power: get(G::AbilityPower),
        attack_speed: attack_speed.clamp(0.0, combat::pace::MAX_ATTACK_SPEED),
        attack_speed_ratio: body.attack_speed_ratio,
        crit_chance: (get(G::CritChance) * crit.chance).clamp(0.0, 1.0),
        crit_damage: ((CRIT_DAMAGE + get(G::CritDamage)) * crit.damage).max(1.0),
        even_crits: crit.even,
        ability_haste: get(G::AbilityHaste).clamp(0.0, combat::pace::MAX_HASTE),
        lethality: get(G::Lethality),
        armor_pen: get(G::ArmorPenPercent),
        magic_pen_flat: get(G::MagicPen),
        magic_pen: get(G::MagicPenPercent),
        life_steal: get(G::LifeSteal),
        omnivamp: get(G::Omnivamp) + get(G::PhysicalVamp),
        tenacity: get(G::Tenacity),
        slow_resist: get(G::SlowResist),
        // Raw: the simulator applies the game's soft caps to the speed of each moment.
        move_speed: (body.move_speed + get(G::MoveSpeed)) * (1.0 + get(G::MoveSpeedPercent)),
        attack_range: body.attack_range + get(G::AttackRange),
        mana: of_mana(body.mana + get(G::Mana)),
        mana_per_5: of_mana(regen(body.mana_per_5, G::BaseManaRegenPercent, G::ManaPerSecond)),
        health_per_5: regen(body.health_per_5, G::BaseHealthRegenPercent, G::HealthPerSecond),
        heal_shield_power: get(G::HealShieldPower),
        healing_received: get(G::HealingReceived),
        base_health: body.health,
        base_armor: body.armor,
        base_magic_resist: body.magic_resist,
        base_mana: body.mana,
        base_move_speed: body.move_speed,
        bonus_attack_speed,
    }
}
