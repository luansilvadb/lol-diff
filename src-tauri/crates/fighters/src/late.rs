//! Most of a fighter can be translated before the items are known, because the simulator reads the
//! stats by itself. What cannot (a product of three stats, a cooldown that depends on attack
//! speed) is translated again for each set of items.

use crate::context::Ctx;

type Make<'a, T> = Box<dyn Fn(&Ctx) -> T + Send + Sync + 'a>;

pub(crate) enum Late<'a, T> {
    Ready(T),
    Later(Make<'a, T>),
}

impl<'a, T: Clone> Late<'a, T> {
    /// Tries `make` without the final stats; it is kept to be run again only when it asked for
    /// them.
    pub fn new(ctx: &Ctx, make: impl Fn(&Ctx) -> T + Send + Sync + 'a) -> Self {
        let asked_before = ctx.take_asked();
        let made = make(ctx);
        let asked = ctx.take_asked();
        if asked_before {
            ctx.ask();
        }
        if asked {
            Self::Later(Box::new(make))
        } else {
            Self::Ready(made)
        }
    }

    pub fn get(&self, ctx: &Ctx) -> T {
        match self {
            Self::Ready(made) => made.clone(),
            Self::Later(make) => make(ctx),
        }
    }
}

impl<T: Clone> Late<'_, Vec<T>> {
    /// Adds what it comes to at the end of `out`.
    pub fn pour(&self, ctx: &Ctx, out: &mut Vec<T>) {
        match self {
            Self::Ready(made) => out.extend_from_slice(made),
            Self::Later(make) => out.extend(make(ctx)),
        }
    }
}
