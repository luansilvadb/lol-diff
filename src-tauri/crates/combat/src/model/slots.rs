//! Which slots of a fighter something is about. A step goes through them many times, and each time
//! it is only after a few.

use crate::sim::constants::{MAX_CASTS, MAX_TRIGGERED};

// What shifts a mask of abilities by a slot of a key counts on the first, `Slots` on the second.
const _: () = assert!(MAX_CASTS <= u16::BITS as usize);
const _: () = assert!(MAX_CASTS + MAX_TRIGGERED <= u64::BITS as usize);

/// Whether `mask`, with a bit for each of `abilities`, names `slot`. The slots run on into what goes
/// off by itself, farther than a mask is wide, and no bit stands for those past its width.
#[inline]
pub(crate) fn named(mask: u16, slot: usize) -> bool {
    slot < u16::BITS as usize && mask & (1 << slot) != 0
}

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
