use combat::{Ability, Aim, Control, Delivery, Packet, PacketEffect, Shape, Slow};

use super::amount::{formula, short};

pub(super) fn ability(of: &Ability) -> String {
    let mut parts = vec![format!("cooldown {} s", short(of.cooldown))];
    let mut add = |yes: bool, text: String| {
        if yes {
            parts.push(text);
        }
    };
    add(of.charges > 1, format!("{} charges", of.charges));
    add(of.mana_cost > 0.0, format!("{} mana", short(of.mana_cost)));
    add(of.cast_time > 0.0, format!("cast {} s", short(of.cast_time)));
    add(of.range > 0.0, format!("range {}", short(of.range)));
    add(of.dash > 0.0, format!("dash {}", short(of.dash)));
    match of.shape {
        Shape::Single => {}
        Shape::Area { targets } => add(true, format!("hits {} enemies", short(targets))),
        Shape::Everyone => add(true, "hits every enemy".to_string()),
        Shape::Beside { targets } => add(true, format!("hits {} beside the target", short(targets))),
    }
    add(of.aimed && of.width <= 0.0, "aimed".to_string());
    add(of.aimed && of.width > 0.0, format!("aimed, {} wide", short(of.width)));
    add(of.on_hit > 0.0, format!("on-hit {}", short(of.on_hit)));
    add(of.resets_attack, "resets the attack".to_string());
    if let Some(channel) = &of.channel {
        let instead = if channel.replaces_attacks { ", instead of attacks" } else { "" };
        add(true, format!("{} shots/s for {} s{instead}", short(channel.per_second), short(channel.seconds)));
    }
    let mut lines = vec![parts.join(", ")];
    lines.extend(of.packets.iter().map(|p| format!("    {}", packet(p))));
    lines.extend(held(&of.controls, &of.slows).into_iter().map(|text| format!("    {text}")));
    if let Some(recast) = &of.recast {
        let each: Vec<String> = recast.packets.iter().map(packet).collect();
        lines.push(format!("    cast again {} times: {}", recast.times, each.join("; ")));
    }
    lines.join("\n")
}

pub(super) fn held(controls: &[Control], slows: &[Slow]) -> Vec<String> {
    let control = |c: &Control| format!("{:?} for {} s", c.kind, short(c.seconds));
    let slow = |s: &Slow| format!("slow of {}% for {} s", short(s.share * 100.0), short(s.seconds));
    controls.iter().map(control).chain(slows.iter().map(slow)).collect()
}

fn packet(of: &Packet) -> String {
    let what = match of.effect {
        PacketEffect::Damage(kind) => format!("{kind:?} damage"),
        PacketEffect::Boost { stat, seconds } => format!("{stat:?} for {} s", short(seconds)),
        PacketEffect::Shield { seconds, magic_only } => {
            format!("{}shield for {} s", if magic_only { "magic " } else { "" }, short(seconds))
        }
        other => format!("{other:?}"),
    };
    let how = match of.delivery {
        Delivery::Instant => String::new(),
        Delivery::OverTime { seconds } => format!(" over {} s", short(seconds)),
        Delivery::NextAttacks { attacks } => format!(" on the next {} attacks", short(attacks)),
        Delivery::OnAttacks { seconds } => format!(" on attacks for {} s", short(seconds)),
    };
    let whom = match of.aim {
        Aim::Enemy => String::new(),
        other => format!(" -> {other:?}"),
    };
    let crit = if of.crit { " (crits)" } else { "" };
    format!("{what} [{}]{how}{whom}{crit}", formula(&of.amount))
}
