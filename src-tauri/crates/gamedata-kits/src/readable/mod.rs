//! A sheet as a person reads it, to check it against the game.

mod mechanics;
mod parts;

use gamedata::kit::{Ability, Kit};

use parts::{formula, number, ranks};

fn headline(of: &Ability) -> String {
    let form = of.form.as_ref().map_or(String::new(), |f| format!(" ({f})"));
    let mut text = format!("{:?}{form} {}  ranks {}  {:?}", of.slot, of.spell, of.ranks, of.target);
    let mut add = |label: &str, value: String| text += &format!("  {label} {value}");
    if !of.cooldown.is_empty() {
        add("cooldown", ranks(&of.cooldown));
    }
    if !of.target_cooldown.is_empty() {
        add("per target", ranks(&of.target_cooldown));
    }
    if !of.cost.is_empty() {
        add("cost", format!("{} {:?}", ranks(&of.cost), of.resource));
    }
    if let Some(upkeep) = &of.upkeep {
        let share = upkeep.share_of_max * 100.0;
        add("a second", format!("{} and {share}% of the bar", ranks(&upkeep.per_second)));
    }
    if let Some(price) = &of.health_cost {
        let per_second = if price.per_second { " a second" } else { "" };
        add("health paid", format!("{}{per_second}", formula(&price.amount)));
        if let Some(spared) = &price.spared {
            add(
                "less",
                format!("{} for {} s after {:?}", formula(&spared.share), number(spared.seconds), spared.after),
            );
        }
    }
    add("cast", number(of.cast_time));
    if let Some(quicker) = &of.quicker_cast {
        add("quicker", formula(quicker));
    }
    if let Some(charge) = of.charge {
        add("held up to", number(charge.seconds));
    }
    if let Some(after) = of.lands_after {
        add("lands after", number(after));
    }
    if let Some(range) = of.range {
        let far = if of.range_by_rank.is_empty() { number(range) } else { ranks(&of.range_by_rank) };
        add("range", far);
    }
    if of.aimed {
        add("aimed", of.width.map_or("width unknown".to_string(), |w| format!("width {}", number(w))));
    }
    if let Some(charges) = &of.charges {
        let by_rank: Vec<f64> = of.charges_by_rank.iter().map(|held| f64::from(*held)).collect();
        let held = if by_rank.is_empty() { charges.max.to_string() } else { ranks(&by_rank) };
        add("charges", format!("{held} recharging in {}", ranks(&charges.recharge)));
    }
    text
}

fn ability(of: &Ability) -> Vec<String> {
    let mut lines = vec![headline(of)];
    let mut add = |text: String| lines.push(format!("  {text}"));
    of.hits.iter().for_each(|h| add(parts::hit(h)));
    of.controls.iter().for_each(|c| add(parts::control(c)));
    of.boosts.iter().for_each(|b| add(parts::boost(b)));
    for state in &of.states {
        add(parts::state(state));
    }
    if let Some(dash) = &of.dash {
        add(format!("dash distance {:?} blink {} to {:?}", dash.distance, dash.blink, dash.to));
    }
    for part in &of.depends {
        let when = if part.unless { "without" } else { "with" };
        add(format!("{} only {when} {:?}", part.what, part.on));
    }
    for help in &of.helps {
        add(format!("{} is for {:?}", help.what, help.whom));
    }
    if of.either {
        add("helps or harms, never both".to_string());
    }
    if let Some(empowered) = &of.empowered {
        add(format!("empowers the next {} attacks, seconds {:?}", empowered.attacks, empowered.seconds));
    }
    if let Some(by) = &of.cooldown_by_attack_speed {
        add(format!("cooldown loses {} per 100% bonus attack speed, {} at most", by.per_bonus, by.at_most));
    }
    for shred in &of.shreds {
        let of_stat = |f: &Option<_>| f.as_ref().map_or("-".to_string(), formula);
        let unit = if shred.percent { "share" } else { "points" };
        add(format!(
            "shred armor {} magic resist {} ({unit}) for {}s",
            of_stat(&shred.armor),
            of_stat(&shred.magic_resist),
            number(shred.seconds)
        ));
    }
    for back in &of.refunds {
        let seconds = back.refund.seconds.as_ref().map_or(String::new(), |f| format!(" seconds {}", formula(f)));
        let share = back.refund.share.as_ref().map_or(String::new(), |f| format!(" share {}", formula(f)));
        add(format!("refund on {:?} of {:?}{seconds}{share}", back.on, back.refund.what));
    }
    of.unresolved.iter().for_each(|u| add(format!("UNRESOLVED {}: {}", u.what, u.why)));
    lines
}

/// The whole sheet as text.
pub fn readable(kit: &Kit) -> String {
    let attack = &kit.attack;
    let mut lines = vec![format!(
        "== {} ==\nattack  range {} {}  windup {}  speed {} (ratio {}, +{} per level)",
        kit.champion,
        number(attack.range),
        if attack.ranged { "ranged" } else { "melee" },
        number(attack.windup),
        number(attack.base_attack_speed),
        number(attack.attack_speed_ratio),
        number(attack.attack_speed_per_level),
    )];
    lines.extend(kit.abilities.iter().flat_map(ability));
    if !kit.mechanics.is_empty() {
        lines.push("mechanics".to_string());
        lines.extend(kit.mechanics.iter().flat_map(mechanics::lines));
    }
    lines.extend(kit.review.iter().map(|why| format!("REVIEW {why}")));
    lines.join("\n")
}
