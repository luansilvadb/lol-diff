//! Which atoms of a sheet keep which promise of the words.

use gamedata_kits::Promise;

use super::atoms::Atoms;

/// The beginnings of the atoms that keep `promise`, and how a person reads the promise.
fn keeps(promise: Promise) -> (&'static str, &'static [&'static str]) {
    use Promise::*;
    match promise {
        Physical => ("physical damage", &["hit Physical", "effect Store", "effect OnHit"]),
        Magic => ("magic damage", &["hit Magic", "effect Store", "effect OnHit"]),
        TrueDamage => ("true damage", &["hit True", "effect Execute", "effect Crit"]),
        Heal => (
            "healing",
            &[
                "hit Heal",
                "boost LifeSteal",
                "boost Omnivamp",
                "boost HealingReceived",
                "effect Revive",
                "effect Overheal",
                "effect Restore",
                "effect Chain",
                "mechanic Drain",
                "mechanic GivesBack",
                "mechanic Banks",
                "mechanic KeepsDamage",
            ],
        ),
        Shield => ("a shield", &["hit Shield", "effect Shield", "effect Overheal"]),
        Slow => ("a slow", &["control Slow", "control Drowsy"]),
        Stun => ("a stun", &["control Stun"]),
        Root => ("a root", &["control Root"]),
        Airborne => ("a knock up, knock back or pull", &["control KnockUp", "control KnockBack", "control Pull"]),
        Fear => ("a fear", &["control Fear"]),
        Charm => ("a charm", &["control Charm"]),
        Taunt => ("a taunt", &["control Taunt"]),
        Silence => ("a silence", &["control Silence", "control Polymorph"]),
        Suppress => ("a suppression", &["control Suppress"]),
        Sleep => ("sleep", &["control Sleep", "control Drowsy"]),
        Execute => {
            ("an execution", &["effect Execute", "mechanic Execute", "mechanic ExecuteUnder", "mechanic Milestone", "below"])
        }
        Refund => (
            "cooldown given back",
            &[
                "refund",
                "effect Refund",
                "mechanic Reset",
                "mechanic During",
                "mechanic QuickerBy",
                "mechanic KeyHaste",
                "mechanic Ramps",
                "mechanic CountsSooner",
                "mechanic Charged",
                "mechanic SpendsCharges",
                "mechanic Extends",
                "mechanic Evolves",
                "boost AbilityHaste",
            ],
        ),
        Stacks => (
            "stacks",
            &[
                "mechanic Counter",
                "mechanic Stacking",
                "mechanic EveryNth",
                "mechanic Stored",
                "mechanic AtMaxStacks",
                "mechanic Building",
                "mechanic Primed",
                "mechanic Milestone",
                "mechanic Ramps",
                "mechanic QuickerBy",
                "mechanic Gate",
                "mechanic Charged",
                "mechanic Steal",
                "effect Stacking",
                "effect Store",
                "growth",
                "charges",
            ],
        ),
        Recast => (
            "a second cast",
            &[
                "mechanic Recast",
                "mechanic Echo",
                "mechanic Gate",
                "mechanic Charged",
                "mechanic NeedsForm",
                "form",
                "charges",
                "several",
            ],
        ),
        Amplify => (
            "more damage",
            &[
                "boost Damage",
                "effect Amplify",
                "effect Expose",
                "effect Mark",
                "shred",
                "mechanic Ramps",
                "mechanic Mark",
                "mechanic Primed",
                "below",
            ],
        ),
        Penetration => (
            "penetration or armor and magic resist taken",
            &[
                "shred",
                "effect Shred",
                "boost ArmorPenPercent",
                "boost MagicPenPercent",
                "boost Lethality",
                "boost MagicPen",
                "mechanic Pierces",
            ],
        ),
        Restore => ("mana or energy given back", &["effect Restore", "effect RestoreEnergy"]),
        Untargetable => ("being untargetable", &["state Untargetable", "state Stasis"]),
        Invulnerable => (
            "being invulnerable or in stasis",
            &["state Invulnerable", "state Stasis", "state Undying", "state Shrouded", "mechanic PastDeath"],
        ),
        Revive => ("coming back to life", &["effect Revive", "mechanic Revive", "mechanic PastDeath"]),
        MoveSpeed => ("move speed", &["boost MoveSpeed", "boost FlatMoveSpeed"]),
        AttackSpeed => ("attack speed", &["boost AttackSpeed"]),
        Resists => ("armor or magic resist", &["boost Armor", "boost MagicResist", "mechanic Steal"]),
        Reduction => (
            "damage reduction",
            &[
                "boost DamageReduction",
                "boost MagicReduction",
                "boost PhysicalReduction",
                "boost FlatReduction",
                "boost FlatPhysicalReduction",
                "effect Mitigate",
                "effect Defer",
                "effect Redirect",
                "mechanic BlocksFirst",
                "mechanic Shrugs",
                "state Block",
                "state Dodge",
            ],
        ),
        Splash => ("damage to the enemies around the target", &["area", "mechanic Spreads", "mechanic SplitsAttack"]),
        Allies => ("something for allies", &["ally"]),
    }
}

/// None when the sheet keeps the promise and the fight counts it; `Some(true)` when it has it but
/// never counts it; `Some(false)` when it has no trace of it.
pub(super) fn broken(promise: Promise, atoms: &Atoms) -> Option<bool> {
    let (_, starts) = keeps(promise);
    // Gear grants go by longer names ("MoveSpeedPercent"), but a damage reduction is no raise of
    // the damage.
    let begins = |atom: &str, start: &str| atom.starts_with(start) && (start != "boost Damage" || atom == start);
    let speaks = |atom: &str| starts.iter().any(|start| begins(atom, start));
    let kept: Vec<bool> = atoms.iter().filter(|atom| speaks(&atom.what)).map(|atom| atom.counted).collect();
    (!kept.contains(&true)).then_some(!kept.is_empty())
}

pub(super) fn name(promise: Promise) -> &'static str {
    keeps(promise).0
}

/// Whether `what`, an atom or the name of a promise, is this one's.
pub(super) fn serves(promise: Promise, what: &str) -> bool {
    let (name, atoms) = keeps(promise);
    name == what || atoms.contains(&what)
}

/// Whether finding no trace of `promise` tells something. Measured against the champions checked
/// by hand: of these, a sheet is more often right than wrong when the words say so and it does not.
pub(super) fn telling(promise: Promise) -> bool {
    use Promise::*;
    !matches!(promise, Restore | Execute | Airborne | Recast | Root | Resists)
}

/// The promises the fight counts `atoms` for.
pub(super) fn kept(atoms: &Atoms) -> Vec<&'static str> {
    Promise::ALL.into_iter().filter(|promise| broken(*promise, atoms).is_none()).map(name).collect()
}
