use crate::Problem;
use anyhow::Result;
use inductir_protocol::{Interpretation, VerificationStatus};
use inductir_z3::{Answer, Z3};
use std::time::Duration;

pub struct Solver {
    z3: Z3,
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
        Self {
            z3: Z3::new(timeout, rlimit),
        }
    }

    pub fn remaining(&self) -> Duration {
        self.z3.remaining()
    }

    pub async fn baseline(
        &self,
        source: impl AsRef<str>,
        qgen: bool,
    ) -> Result<(VerificationStatus, String)> {
        Ok(self
            .reachability(source, qgen)
            .await?
            .reachability_verdict())
    }

    pub async fn reachability(&self, source: impl AsRef<str>, qgen: bool) -> Result<SolverAnswer> {
        tracing::info!("Running Spacer on the original query");
        let answer = self.z3.query(source.as_ref(), qgen).await?;
        tracing::debug!(?answer, "Spacer finished");

        Ok(match answer {
            Answer::Sat(()) => SolverAnswer::Sat,
            Answer::Unsat => SolverAnswer::Unsat,
            Answer::Unknown(reason) => SolverAnswer::Unknown(reason),
        })
    }

    pub async fn check_lemmas(&self, problem: &Problem, lemmas: &[Interpretation]) -> Result<()> {
        self.z3.check_lemmas(problem.source(), lemmas).await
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

        let answer = self
            .z3
            .query_with_lemmas(problem.source(), lemmas, qgen)
            .await;

        tracing::debug!(?answer, "Hybrid verification finished");

        Ok(match answer {
            Ok(Answer::Unsat) => VerificationStatus::Safe,
            Err(error) => {
                tracing::warn!("Lemma verification failed: {error:#}");
                VerificationStatus::Unknown
            }
            _ => VerificationStatus::Unknown,
        })
    }
}
