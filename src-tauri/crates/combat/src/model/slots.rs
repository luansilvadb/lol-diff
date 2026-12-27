//! Which slots of a fighter something is about. A step goes through them many times, and each time
//! it is only after a few.

/// One bit a slot: `MAX_CASTS` and `MAX_TRIGGERED` together fit.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Slots(u64);

impl Slots {
    #[inline]
    pub fn add(&mut self, slot: usize) {
        self.0 |= 1 << slot;
    }

    #[inline]
    pub fn each(self) -> impl Iterator<Item = usize> {
        let mut left = self.0;
        std::iter::from_fn(move || {
            let slot = (left != 0).then(|| left.trailing_zeros() as usize);
            left &= left.wrapping_sub(1);
            slot
        })
    }
}

impl FromIterator<usize> for Slots {
    fn from_iter<I: IntoIterator<Item = usize>>(slots: I) -> Self {
        let mut all = Self::default();
        slots.into_iter().for_each(|slot| all.add(slot));
        all
    }
}
