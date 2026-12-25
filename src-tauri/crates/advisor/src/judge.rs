//! The contract with whoever can tell what a set of items is worth in a fight.

/// The three fights a purchase has to be good in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scene {
    Lane,
    /// One or two a side, away from the rest: whoever finds the other starts it.
    Encounter,
    Teamfight,
}

impl Scene {
    pub const ALL: [Scene; 3] = [Scene::Lane, Scene::Encounter, Scene::Teamfight];

    /// Position of the scene in every `[f64; 3]` of this crate.
    pub fn index(self) -> usize {
        match self {
            Scene::Lane => 0,
            Scene::Encounter => 1,
            Scene::Teamfight => 2,
        }
    }
}

/// An item in the inventory, with what its growth has accumulated so far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldItem {
    pub id: u32,
    /// Units of the item's growth (mana charges, stacks); 0 for items that do not grow.
    pub units: f64,
}

/// Everything held at one moment, components included, always in the same order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    items: Vec<HeldItem>,
}

impl Held {
    pub fn new(mut items: Vec<HeldItem>) -> Self {
        items.sort_by(|a, b| a.id.cmp(&b.id).then(a.units.total_cmp(&b.units)));
        Self { items }
    }

    pub fn items(&self) -> &[HeldItem] {
        &self.items
    }

    pub fn has(&self, id: u32) -> bool {
        self.items.iter().any(|item| item.id == id)
    }
}

/// Seconds of fighting my team gains, holding `held` at `minute`, against how things will stand
/// then. It must answer the same for the same question: the crate remembers every answer.
///
/// `minute` is one of a few fixed points ahead of now; the crate draws a line between them.
pub trait Judge: Sync {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64;

    /// The same match with the enemies buying other things just as good, for whoever knows of any.
    /// It only settles which of several equal starts is the safest.
    fn elsewhere(&self) -> Option<&dyn Judge> {
        None
    }
}
