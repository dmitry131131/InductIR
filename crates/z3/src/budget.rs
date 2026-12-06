use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(crate) struct Budget {
    start: Instant,
    timeout: Duration,
    pub(crate) rlimit: u32,
}

impl Budget {
    pub fn new(timeout: Duration, rlimit: u32) -> Self {
        Self {
            start: Instant::now(),
            timeout,
            rlimit,
        }
    }

    pub(crate) fn remaining(self) -> Duration {
        self.timeout.saturating_sub(self.start.elapsed())
    }
}
