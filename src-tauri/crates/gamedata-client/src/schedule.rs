//! How long to wait before looking for new data again.

use std::time::Duration;

const AFTER_SUCCESS: Duration = Duration::from_secs(60 * 60);
const FIRST_RETRY: Duration = Duration::from_secs(5 * 60);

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
        // Four doublings already pass the hour.
        let wait = FIRST_RETRY * (1 << self.failures.min(4));
        self.failures = self.failures.saturating_add(1);
        wait.min(AFTER_SUCCESS)
    }
}
