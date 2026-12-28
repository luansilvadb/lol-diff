//! Every boosted stat, resistance cut and state an ability can give changes some fight.

mod common;

use combat::{Aim, BoostStat, DamageType, Formula, PacketEffect, Resist, StateKind};
use common::coverage::{all_matter, duel, in_cast, pairs, Case, Proof};
use common::dummy::packet;

fn boost(stat: BoostStat) -> PacketEffect {
    PacketEffect::Boost { stat, seconds: 6.0 }
}

/// Every boosted stat, by name and with an amount worth noticing.
fn boosts() -> Vec<(String, (BoostStat, f64))> {
    variants!(BoostStat:
        AttackDamage => (BoostStat::AttackDamage, 60.0),
        AbilityPower => (BoostStat::AbilityPower, 200.0),
        AttackSpeed => (BoostStat::AttackSpeed, 0.6),
        MoveSpeed => (BoostStat::MoveSpeed, 0.4),
        Armor => (BoostStat::Armor, 80.0),
        MagicResist => (BoostStat::MagicResist, 80.0),
        DamageReduction => (BoostStat::DamageReduction, 0.3),
        Damage => (BoostStat::Damage, 0.3),
        AttackRange => (BoostStat::AttackRange, 300.0),
        Health => (BoostStat::Health, 600.0),
        FlatMoveSpeed => (BoostStat::FlatMoveSpeed, 200.0),
        Lethality => (BoostStat::Lethality, 40.0),
        ArmorPen => (BoostStat::ArmorPen, 0.4),
        MagicPen => (BoostStat::MagicPen, 0.4),
        MagicPenFlat => (BoostStat::MagicPenFlat, 30.0),
        CritChance => (BoostStat::CritChance, 0.5),
        CritDamage => (BoostStat::CritDamage, 1.0),
        LifeSteal => (BoostStat::LifeSteal, 0.4),
        Omnivamp => (BoostStat::Omnivamp, 0.4),
        AbilityHaste => (BoostStat::AbilityHaste, 200.0),
        Tenacity => (BoostStat::Tenacity, 0.6),
        SlowResist => (BoostStat::SlowResist, 0.9),
        HealShieldPower => (BoostStat::HealShieldPower, 1.0),
        HealingReceived => (BoostStat::HealingReceived, 1.0),
    )
}

/// A duel where reach and legs matter as much as strength: a short arm against a long one.
fn chase() -> Case {
    let mut case = duel();
    case.0[0].abilities.truncate(1);
    case.0[0].abilities[0].cooldown = 4.0;
    case.0[0].abilities[0].mana_cost = 0.0;
    // Something that reads ability power and meets magic resistance.
    case.0[0]
        .effects
        .push(combat::Effect::OnHit(combat::Strike::new(
            DamageType::Magic,
            Formula::flat(30.0).plus(combat::Stat::AbilityPower, combat::Scope::Total, 0.3),
        )));
    case
}

#[test]
fn every_boost_matters_on_the_caster() {
    let base = chase();
    let proofs: Vec<Proof> = boosts()
        .iter()
        .map(|(name, (stat, amount))| {
            // These two only show with heals or shields to raise.
            let healing = [BoostStat::HealShieldPower, BoostStat::HealingReceived];
            let case = if healing.contains(stat) {
                duel()
            } else {
                base.clone()
            };
            in_cast(name, &case, packet(boost(*stat), *amount, Aim::Caster))
        })
        .collect();
    all_matter(&proofs);
}

#[test]
fn every_resistance_cut_and_state_matters() {
    let base = chase();
    let cuts = variants!(Resist:
        Armor => packet(PacketEffect::Reduction { stat: Resist::Armor, seconds: 6.0 }, 0.4, Aim::Enemy),
        MagicResist => packet(PacketEffect::Reduction { stat: Resist::MagicResist, seconds: 6.0 }, 0.4, Aim::Enemy),
    );
    let state = |kind| {
        // Long enough to still be up whenever death comes.
        let seconds = if kind == StateKind::Undying {
            30.0
        } else {
            2.0
        };
        packet(PacketEffect::State { kind, seconds }, 0.0, Aim::Caster)
    };
    // A magic turret on my side and a caster against it, so a shield has a spell to stop.
    let states = variants!(StateKind:
        Invulnerable => state(StateKind::Invulnerable),
        Untargetable => state(StateKind::Untargetable),
        CcImmune => state(StateKind::CcImmune),
        SpellShield => state(StateKind::SpellShield),
        Undying => state(StateKind::Undying),
        Stasis => state(StateKind::Stasis),
        Evasive => state(StateKind::Evasive),
        Invisible => state(StateKind::Invisible),
        Walled => state(StateKind::Walled),
        Shrouded => state(StateKind::Shrouded),
    );
    let mut dying = base.clone();
    dying.0[0].current_health = Some(300.0);
    let proofs: Vec<Proof> = cuts
        .into_iter()
        .chain(states)
        .map(|(name, given)| {
            // Going unseen only matters with someone else to look at.
            let team = pairs();
            let case = match () {
                () if name.ends_with("Undying") => &dying,
                () if name.ends_with("Invisible") => &team,
                () => &base,
            };
            in_cast(&name, case, given)
        })
        .collect();
    all_matter(&proofs);
}
