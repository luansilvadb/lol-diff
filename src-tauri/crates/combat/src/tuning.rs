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
    ([$($(#[$doc:meta])* $name:ident = $value:literal in $least:literal..=$most:literal;)+]
     [$($(#[$why:meta])* $seen:ident = $found:literal;)+]) => {
        /// A value for every knob, and what was read straight off recorded fights, which no search is
        /// to move; `default()` is what `simulate` uses.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Tuning {
            $($(#[$doc])* pub $name: f64,)+
            $($(#[$why])* pub $seen: f64,)+
        }

        /// Every knob, in the order `Tuning::get` and `Tuning::set` count them.
        pub const KNOBS: &[Knob] = &[
            $(Knob { name: stringify!($name), least: $least, most: $most },)+
        ];

        impl Default for Tuning {
            fn default() -> Self {
                Self { $($name: $value,)+ $($seen: $found,)+ }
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
    [
    /// Attention a back liner draws against a front liner's 1, from a ranged attacker. From a melee
    /// one it draws the same as anyone it gets to: over the damage that each of 60 000 real deaths
    /// took from each enemy, turning melee fighters to the front line only made the shares worse.
    back_focus = 0.6 in 0.1..=1.0;
    /// Share of its speed left to whoever backs off while still attacking.
    kite_speed = 0.55 in 0.2..=0.9;
    /// Seconds of fighting by which half of the team fights, and of the ambushes, are over: for two
    /// people, the seconds on the clock.
    fight_seconds = 8.5 in 4.0..=20.0;
    /// The same in a lane, where most of it is trades that both sides walk away from.
    trade_seconds = 5.8 in 2.0..=12.0;
    /// What leaving a fight alive with nothing left costs, in deaths. With a third of the bar or
    /// more it costs nothing.
    close_call = 0.9 in 0.0..=1.0;
    /// The same in a lane, where there is a tower to go back to.
    lane_close_call = 0.33 in 0.0..=1.0;
    /// Chance, per second, of getting away for a side that is losing and that nothing holds. Little,
    /// since the two lengths above already count the fights that end because somebody left.
    escape = 0.15 in 0.0..=1.0;
    /// Share of its speed that someone manages to put into walking out of what is aimed at it:
    /// nobody sees every shot coming, nor is free to step any way.
    dodging = 0.55 in 0.2..=1.2;
    /// Enemies past the first that an area gets, of those it could with everyone fighting side by
    /// side: they seldom stand that close.
    bunched = 0.6 in 0.1..=1.0;
    /// Seconds between one fight and the next, over which what was spent comes back: what takes
    /// longer than that is there in only some of the fights.
    between_fights = 60.0 in 30.0..=180.0;
    ]
    [
    /// Share of the time someone could attack in which it does, if attacks are what it lives off:
    /// the rest goes to walking, stepping aside and looking for an opening.
    attacking = 0.45;
    /// Seconds that an ability used on enemies takes besides its cast: to line it up, and between
    /// one key and the next.
    aiming = 0.75;
    ]
}

impl Tuning {
    /// The same without what is no number, or would divide by nothing.
    pub(crate) fn sane(mut self) -> Self {
        let mut usual = Self::default();
        let sane = |own: f64, usual: f64| if own.is_nan() { usual } else { own.max(0.0) };
        for (own, usual) in self.slots().into_iter().zip(usual.slots()) {
            *own = sane(*own, *usual);
        }
        self.attacking = sane(self.attacking, usual.attacking);
        self.aiming = sane(self.aiming, usual.aiming);
        // Only a length can be without end: a fight may be sure to go on to the last one standing.
        for length in [
            &mut self.fight_seconds,
            &mut self.trade_seconds,
            &mut self.between_fights,
        ] {
            *length = length.max(0.1);
        }
        for other in [
            &mut self.back_focus,
            &mut self.kite_speed,
            &mut self.close_call,
            &mut self.lane_close_call,
            &mut self.escape,
            &mut self.dodging,
            &mut self.bunched,
            &mut self.aiming,
        ] {
            *other = other.min(100.0);
        }
        self
    }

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
