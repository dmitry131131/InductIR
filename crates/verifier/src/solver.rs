use crate::Problem;
use crate::chc::LemmaPlan;
use anyhow::Result;
use inductir_protocol::{Interpretation, VerificationStatus};
use inductir_z3::{Answer, Z3};
use std::time::Duration;

pub struct Solver {
    pub timeout: Duration,
    pub rlimit: u32,
}

#[derive(Debug)]
pub enum SolverAnswer {
    Sat,
    Unsat,
    Unknown(String),
}

impl SolverAnswer {
    pub fn reachability_verdict(&self) -> (VerificationStatus, String) {
        match self {
            Self::Unsat => (
                VerificationStatus::Safe,
                "The original error query is unreachable".into(),
            ),
            Self::Sat => (
                VerificationStatus::Unknown,
                "Error reachable in CHC; concrete execution unconfirmed".into(),
            ),
            Self::Unknown(reason) => (VerificationStatus::Unknown, reason.clone()),
        }
    }
}

impl Solver {
    pub fn new(timeout: Duration, rlimit: u32) -> Self {
        Self { timeout, rlimit }
    }

    pub async fn baseline(
        &self,
        problem: &Problem,
        qgen: bool,
    ) -> Result<(VerificationStatus, String)> {
        Ok(self
            .reachability(problem, qgen)
            .await?
            .reachability_verdict())
    }

    pub async fn reachability(&self, problem: &Problem, qgen: bool) -> Result<SolverAnswer> {
        let z3 = Z3::new(self.timeout, self.rlimit);
        let answer = z3.query(problem.source(), qgen).await?;

        Ok(match answer {
            Answer::Sat(()) => SolverAnswer::Sat,
            Answer::Unsat => SolverAnswer::Unsat,
            Answer::Unknown(reason) => SolverAnswer::Unknown(reason),
        })
    }

    pub async fn hybrid(
        &self,
        problem: &Problem,
        lemmas: &[Interpretation],
        qgen: bool,
    ) -> Result<VerificationStatus> {
        if lemmas.is_empty() {
            return Ok(self.baseline(problem, qgen).await?.0);
        }

        let z3 = Z3::new(self.timeout, self.rlimit);

        let Ok(plan) = LemmaPlan::build(problem, lemmas) else {
            return Ok(VerificationStatus::Unknown);
        };

        for obligation in plan.obligations {
            let answer = z3.check(&plan.prelude, &obligation).await;

            if !matches!(answer, Ok(Answer::Unsat)) {
                return Ok(VerificationStatus::Unknown);
            }
        }

        Ok(match z3.query(&plan.source, qgen).await {
            Ok(Answer::Unsat) => VerificationStatus::Safe,
            _ => VerificationStatus::Unknown,
        })
    }
}
