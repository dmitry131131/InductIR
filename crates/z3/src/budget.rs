use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(crate) struct Budget {
    start: Instant,
    timeout: Option<Duration>,
    pub(crate) rlimit: u32,
}

impl Budget {
    pub fn new(timeout: impl Into<Option<Duration>>, rlimit: u32) -> Self {
        Self {
            start: Instant::now(),
            timeout: timeout.into(),
            rlimit,
        }
    }

    pub(crate) fn limited(self, limit: impl Into<Option<Duration>>) -> Self {
        Self::new(
            self.remaining().into_iter().chain(limit.into()).min(),
            self.rlimit,
        )
    }

    pub(crate) fn remaining(self) -> Option<Duration> {
        self.timeout.map(|d| d.saturating_sub(self.start.elapsed()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attempts_respect_both_optional_deadlines() {
        let unlimited = Budget::new(None, 0);
        let expired = Budget::new(Duration::ZERO, 0);
        let limit = Duration::from_secs(60);

        assert_eq!(unlimited.limited(None).remaining(), None);
        assert!(unlimited.limited(limit).remaining().unwrap() <= limit);
        assert_eq!(expired.limited(None).remaining(), Some(Duration::ZERO));
        assert_eq!(expired.limited(limit).remaining(), Some(Duration::ZERO));
    }
}
