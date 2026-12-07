use crate::budget::Budget;
use std::time::Duration;

pub struct Z3 {
    pub(crate) budget: Budget,
}

impl Z3 {
    pub fn new(timeout: Duration, rlimit: u32) -> Self {
        Self {
            budget: Budget::new(timeout, rlimit),
        }
    }

    pub fn remaining(&self) -> Duration {
        self.budget.remaining()
    }
}

#[derive(Debug)]
pub enum Answer<T> {
    Sat(T),
    Unsat,
    Unknown(String),
}
