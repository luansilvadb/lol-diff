//! A match as it is asked about: who the ten are, where, and what they hold.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seat {
    pub champion: String,
    pub lane: Option<String>,
    pub items: Vec<u32>,
}

/// What is not known is left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Match {
    pub me: Seat,
    pub allies: Vec<Seat>,
    pub enemies: Vec<Seat>,
    /// A rune brings the first boots later on, and the shop sells none until then.
    pub boots_wait: bool,
}

impl Match {
    /// The enemy of my lane.
    pub fn rival(&self) -> Option<&Seat> {
        let lane = self.me.lane.as_deref()?;
        self.enemies.iter().find(|enemy| enemy.lane.as_deref() == Some(lane))
    }
}
