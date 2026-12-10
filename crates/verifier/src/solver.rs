use crate::{Problem, QueryRun};
use anyhow::Result;
use inductir_protocol::{Interpretation, VerificationStatus};
use inductir_z3::{Answer, Z3};
use std::sync::Arc;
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

impl From<Answer<()>> for SolverAnswer {
    fn from(answer: Answer<()>) -> Self {
        match answer {
            Answer::Sat(()) => Self::Sat,
            Answer::Unsat => Self::Unsat,
            Answer::Unknown(reason) => Self::Unknown(reason),
        }
    }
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
    pub fn new(timeout: impl Into<Option<Duration>>, rlimit: u32) -> Self {
        Self {
            z3: Z3::new(timeout, rlimit),
        }
    }

    pub fn remaining(&self) -> Option<Duration> {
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

        Ok(answer.into())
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
        Ok(self.hybrid_verdict(problem, lemmas, qgen).await?.0)
    }

    pub async fn hybrid_verdict(
        &self,
        problem: &Problem,
        lemmas: &[Interpretation],
        qgen: bool,
    ) -> Result<(VerificationStatus, String)> {
        let run = Arc::new(QueryRun::new(problem.source())?);
        self.run_queries(run, lemmas, qgen, self.remaining()).await
    }

    pub async fn run_queries(
        &self,
        run: Arc<QueryRun>,
        lemmas: &[Interpretation],
        qgen: bool,
        limit: impl Into<Option<Duration>>,
    ) -> Result<(VerificationStatus, String)> {
        tracing::info!("Checking pending queries");
        let answer = self
            .z3
            .query_pending(Arc::clone(&run), lemmas, qgen, limit)
            .await;

        let answer = match answer {
            Ok(answer) => SolverAnswer::from(answer),
            Err(error) if lemmas.is_empty() => return Err(error),
            Err(error) => {
                tracing::warn!("Lemma verification failed: {error:#}");
                SolverAnswer::Unknown(format!("{error:#}"))
            }
        };

        tracing::debug!(?answer, lemma_count = lemmas.len(), targets = ?run.outcomes(), "Pending query check finished");
        Ok(answer.reachability_verdict())
    }
}
