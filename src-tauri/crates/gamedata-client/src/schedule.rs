//! How long to wait before looking for new data again.

use std::time::Duration;

const AFTER_SUCCESS: Duration = Duration::from_secs(60 * 60);
const FIRST_RETRY: Duration = Duration::from_secs(5 * 60);
const FIRST_RETRY_WITHOUT_BASE: Duration = Duration::from_secs(30);

/// Counts the failures in a row: 5 min after the first, doubling up to 1 h.
#[derive(Debug, Default)]
pub struct Schedule {
    failures: u32,
}

impl Schedule {
    pub fn after(&mut self, succeeded: bool) -> Duration {
        if succeeded {
            self.failures = 0;
            return AFTER_SUCCESS;
        }
        self.retry(FIRST_RETRY, AFTER_SUCCESS)
    }

    /// With nothing to show it cannot wait that long: 30 s, doubling up to 5 min.
    pub fn without_base(&mut self) -> Duration {
        self.retry(FIRST_RETRY_WITHOUT_BASE, FIRST_RETRY)
    }

    fn retry(&mut self, first: Duration, most: Duration) -> Duration {
        // Five doublings already pass either ceiling.
        let wait = first * (1 << self.failures.min(5));
        self.failures = self.failures.saturating_add(1);
        wait.min(most)
    }
}
