//! The numbers that are a choice of the model rather than a rule of the game, and that the facts
//! of real matches can teach. Whoever searches them walks [`KNOBS`] by index and needs no name.

/// One number that can be tuned, and the range in which it still means something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knob {
    pub name: &'static str,
    pub least: f64,
    pub most: f64,
}

macro_rules! knobs {
    ($($(#[$doc:meta])* $name:ident = $value:literal in $least:literal..=$most:literal;)+) => {
        /// A value for every knob; `default()` is what `simulate` uses.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Tuning {
            $($(#[$doc])* pub $name: f64,)+
        }

        /// Every knob, in the order `Tuning::get` and `Tuning::set` count them.
        pub const KNOBS: &[Knob] = &[
            $(Knob { name: stringify!($name), least: $least, most: $most },)+
        ];

        impl Default for Tuning {
            fn default() -> Self {
                Self { $($name: $value,)+ }
            }
        }

        impl Tuning {
            fn slots(&mut self) -> [&mut f64; KNOBS.len()] {
                [$(&mut self.$name,)+]
            }
        }
    };
}

knobs! {
    /// Attention a back liner draws against a front liner's 1, from a ranged attacker.
    back_focus_ranged = 0.5 in 0.1..=1.0;
    /// The same from a melee attacker, who has to get past the front line.
    back_focus_melee = 0.35 in 0.05..=1.0;
    /// Share of its speed left to whoever backs off while still attacking.
    kite_speed = 0.55 in 0.2..=0.9;
    /// Seconds of fighting by which half of the team fights, and of the ambushes, are over: for two
    /// people, the seconds on the clock.
    fight_seconds = 6.5 in 4.0..=20.0;
    /// The same in a lane, where most of it is trades that both sides walk away from.
    trade_seconds = 4.5 in 2.0..=12.0;
    /// What leaving a fight alive with nothing left costs, in deaths. With a third of the bar or
    /// more it costs nothing.
    close_call = 0.9 in 0.0..=1.0;
    /// The same in a lane, where there is a tower to go back to.
    lane_close_call = 0.33 in 0.0..=1.0;
    /// Chance, per second, of getting away for a side that is losing and that nothing holds.
    escape = 0.25 in 0.0..=1.0;
    /// How much people turn to whoever falls fast: attention goes with this power of frailty. In
    /// decoded matches they do not: the tough take a little more, for being closer.
    focus_frail = 0.0 in -0.5..=1.0;
    /// Seconds between one fight and the next, over which what was spent comes back: what takes
    /// longer than that is there in only some of the fights.
    between_fights = 60.0 in 30.0..=180.0;
}

impl Tuning {
    /// The value of `KNOBS[index]`; 0 for an index past the last.
    pub fn get(&self, index: usize) -> f64 {
        let mut own = *self;
        own.slots().get(index).map_or(0.0, |slot| **slot)
    }

    /// Sets `KNOBS[index]`, brought into its range. An index past the last changes nothing.
    pub fn set(&mut self, index: usize, value: f64) {
        if let (Some(knob), Some(slot)) = (KNOBS.get(index), self.slots().get_mut(index)) {
            if value.is_finite() {
                **slot = value.clamp(knob.least, knob.most);
            }
        }
    }
}
