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

    /// Its own of three things kept in that order.
    pub fn of<T>(self, [lane, encounter, teamfight]: &[T; 3]) -> &T {
        match self {
            Scene::Lane => lane,
            Scene::Encounter => encounter,
            Scene::Teamfight => teamfight,
        }
    }
}

/// Two figures of each scene made into one.
pub fn paired<A, B, C>(a: [A; 3], b: [B; 3], make: impl Fn(A, B) -> C) -> [C; 3] {
    let ([a0, a1, a2], [b0, b1, b2]) = (a, b);
    [make(a0, b0), make(a1, b1), make(a2, b2)]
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

    /// The same match with me as strong as is usual by now, holding what I hold, for whoever knows
    /// that I am not. What to go for is chosen there: with my own strength a little more or less
    /// gold would turn a tie over for no reason.
    fn usual(&self) -> Option<&dyn Judge> {
        None
    }

    /// Nobody waits for the answer any more. From then on the judge may say anything, and whatever
    /// is still being worked out ends as soon as it can: the answer is not one.
    fn stopped(&self) -> bool {
        false
    }
}
