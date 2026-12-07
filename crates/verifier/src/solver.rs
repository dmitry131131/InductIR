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
        tracing::info!("Running Spacer on the original query");
        let z3 = Z3::new(self.timeout, self.rlimit);
        let answer = z3.query(problem.source(), qgen).await?;
        tracing::debug!(?answer, "Spacer finished");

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

        let plan = match LemmaPlan::build(problem, lemmas) {
            Ok(plan) => plan,
            Err(error) => {
                tracing::warn!("Rejected proposed lemmas: {error:#}");
                return Ok(VerificationStatus::Unknown);
            }
        };

        tracing::info!(count = plan.obligations.len(), "Checking lemma obligations");

        for (index, obligation) in plan.obligations.into_iter().enumerate() {
            let answer = z3.check(&plan.prelude, &obligation).await;
            tracing::trace!(obligation = index + 1, ?answer, "Checked lemma obligation");

            if !matches!(answer, Ok(Answer::Unsat)) {
                tracing::warn!(
                    obligation = index + 1,
                    ?answer,
                    "Could not prove lemma obligation"
                );
                return Ok(VerificationStatus::Unknown);
            }
        }

        tracing::info!("Running Spacer with verified lemmas");
        let answer = z3.query(&plan.source, qgen).await;
        tracing::debug!(?answer, "Spacer finished");

        Ok(match answer {
            Ok(Answer::Unsat) => VerificationStatus::Safe,
            Err(error) => {
                tracing::warn!("Spacer query with verified lemmas failed: {error:#}");
                VerificationStatus::Unknown
            }
            _ => VerificationStatus::Unknown,
        })
    }
}
