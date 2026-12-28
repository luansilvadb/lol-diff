//! Corrections of the key itself: its cast, its cost, its reach and where it takes the champion.

macro_rules! keys {
    ([$next:ident $($later:ident)*] $($before:tt)*) => {
        $next! {
            [$($later)*] $($before)*
            /// A spell of this key that the champion's records do not place.
            Form(Slot, Name),
            /// The next so many attacks are empowered, for that long.
            Empowers(At, Num, Option<Num>),
            DropDash(At),
            /// The champion moves that far; None where the files do not say.
            Dash {
                at: At,
                distance: Option<Num>,
                blink: bool,
            },
            /// The champion moves that far with each of those, with no key for it.
            DashWith {
                at: At,
                distance: Num,
                barefoot: Option<Num>,
                with: Trigger,
            },
            /// The records time the animation, not what the champion waits (a cast without a pause, a
            /// channel).
            CastTime(At, Num),
            /// A formula of the records that says how long the cast takes, by attack speed.
            CastTimeBy(At, Name),
            /// The cast is a hundredth of a second shorter for each `per_hundredth` (0.07: 7%) of bonus
            /// attack speed, down to `least`.
            QuickerCast {
                at: At,
                from: Num,
                least: Num,
                per_hundredth: Num,
            },
            /// A channel the records do not name: the champion stands still, and a stun ends it.
            Channeled(At),
            /// The same where what it does begins at once: the champion is still at it for that long.
            ChannelsOn(At, Num),
            /// The damage of that channel comes in one blow at its end, or as it is broken, for as much
            /// of it as had gone by.
            BlowsAtEnd(At),
            /// Seconds between the cast and what it does, the flight of a projectile left out.
            LandsAfter(At, Num),
            /// What it throws takes as long to land wherever it goes: the time of that record, and
            /// not the speed the reading found.
            Flight(At, At),
            /// What the reading left open under that name is said by another piece.
            Explained(At, Name),
            /// Everything the ability deals grows with the ultimate's rank, not with one of its own.
            FollowsUltimate(At),
            /// Keys that do not make the champion stop: the records time their animation.
            NoCast(&'static [At]),
            /// Keys whose records give no cast time, which the game then takes as half a second.
            DefaultCast(&'static [At]),
            /// How far the key reaches, where the record says "anywhere" and leaves the rest to its script.
            Reaches(At, Num),
            /// How fast it flies, or the champion does with it, where no record says.
            Speed(At, Num),
            /// How far the key reaches and dashes once held to its most.
            ChargesTo(At, Num),
            /// The key is aimed as that spell of its own: how far, how fast, at what.
            AimedAs(At, At),
            /// Whom the keys land on, where the records say otherwise: one, for a shot that goes no farther than
            /// the first it meets, or those around, for one that goes off where it lands.
            LandsOn(&'static [At], Target),
            /// What it leaves on the ground works only on whoever stands in it, who walks out; its damage
            /// goes on for so many seconds after.
            Ground(At, Num),
            /// The base attack speed grows by that much per level, and nothing else raises it.
            OwnPace(At, Name),
            /// The attacks are ranged and reach that far, which the champion's record does not say.
            Shoots(u16),
            /// How many points the key takes, where the files list fewer.
            Points(At, u8),
            /// Held for longer it does something no fight wants.
            LetGo(At),
            /// What the key's uses have counted is kept, however long ago they were.
            Banks(At),
            /// Held all the way, what the key sets off on its target hits that much harder.
            ChargeAmplifies(At, Num),
            /// Seconds until the held key is at its most, its cast included.
            ChargedIn(At, Num),
            /// That share of the health it costs is not paid for so long after another key lands.
            Spares {
                at: At,
                share: Name,
                after: Slot,
                seconds: Num,
            },
            /// The champion's attacks reach that far from those levels on: (level, whole range).
            ReachByLevel(At, &'static [(Name, Name)]),
            /// The key as it is in a form of the champion, a copy to correct under the name "Form/Q".
            Variant(At, Name),
        }
    };
}
pub(super) use keys;
