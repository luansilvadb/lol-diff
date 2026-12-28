use super::{Stacks, Strike};

/// A second way to make the basic attack, held in turns with the first as the fight calls for it:
/// for what the first one does not reach, for enemies beside the target, and otherwise the first.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct SecondAttack {
    /// How much farther it reaches than the first.
    pub further: f64,
    /// What one of its attacks deals to whom it is aimed at, in place of the attack damage.
    pub hits: Vec<Strike>,
    /// The most enemies beside the target that take the same, without the effects on hit.
    pub beside: f64,
    /// Share of the attack speed gained in the fight that does not count with it, and the attack
    /// speed of the stats that does not either.
    pub slower: f64,
    pub lost: f64,
    /// Mana each of its attacks takes; with none left the first one goes on.
    pub mana: f64,
    /// Share of the moments when one of the two serves better in which that one is in hand.
    pub right: f64,
    /// Stacks of the first one: only its attacks gain them, and only it has what they give.
    pub first: Stacks,
}
