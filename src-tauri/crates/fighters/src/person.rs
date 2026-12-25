/// Who fights, apart from the items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Person {
    /// The champion's id, in any case: "MonkeyKing".
    pub champion: String,
    pub level: u8,
    /// Minute of the match, which runes and lasting stacks grow with.
    pub minute: f64,
    pub runes: Vec<u32>,
    pub shards: Vec<u32>,
    pub spells: Vec<u32>,
    /// Ranks of Q, W, E and R; `None` follows the usual order for the level.
    pub ranks: Option<[u8; 4]>,
    /// Stacks known from the match, by the name the sheet gives them. The rest are estimated.
    pub counters: Vec<(String, f64)>,
    /// Nobody else on its team: what helps allies then does nothing.
    pub alone: bool,
}
