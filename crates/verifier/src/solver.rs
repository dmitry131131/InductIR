use crate::Problem;
use crate::chc::LemmaPlan;
use anyhow::{Context, Result, bail};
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
        let answer = self.z3.query(problem.source(), qgen).await?;
        tracing::debug!(?answer, "Spacer finished");

        Ok(match answer {
            Answer::Sat(()) => SolverAnswer::Sat,
            Answer::Unsat => SolverAnswer::Unsat,
            Answer::Unknown(reason) => SolverAnswer::Unknown(reason),
        })
    }

    pub async fn check_lemmas(&self, problem: &Problem, lemmas: &[Interpretation]) -> Result<()> {
        verified_plan(&self.z3, problem, lemmas).await?;
        Ok(())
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

        let plan = match verified_plan(&self.z3, problem, lemmas).await {
            Ok(source) => source,
            Err(error) => {
                tracing::warn!("Rejected proposed lemmas: {error:#}");
                return Ok(VerificationStatus::Unknown);
            }
        };

        if let Some(premises) = &plan.query_premises {
            // The verified interpretation overapproximates every reachable tuple.
            // If no query rule can fire in it, the original query is unreachable.
            let error_case = format!("(or false {})", premises.join(" "));

            match self.z3.check(&plan.prelude, &error_case).await {
                Ok(Answer::Unsat) => {
                    tracing::info!("Verified lemmas exclude every rule deriving the query");
                    return Ok(VerificationStatus::Safe);
                }
                answer => tracing::debug!(
                    ?answer,
                    "Verified lemmas do not establish query unreachability"
                ),
            }
        }

        tracing::info!("Running Spacer with verified lemmas");
        let answer = self.z3.query(&plan.source, qgen).await;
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

async fn verified_plan(z3: &Z3, problem: &Problem, lemmas: &[Interpretation]) -> Result<LemmaPlan> {
    let plan = LemmaPlan::build(problem, lemmas)?;
    tracing::info!(count = plan.obligations.len(), "Checking lemma obligations");

    for rule in &plan.obligations {
        let answer = z3
            .check(&plan.prelude, &format!("(not {rule})"))
            .await
            .with_context(|| format!("Cannot check rule {rule}"))?;

        tracing::trace!(%rule, ?answer, "Checked lemma obligation");

        match answer {
            Answer::Unsat => {}
            Answer::Sat(()) => bail!("The proposed lemmas do not hold for rule {rule}"),
            Answer::Unknown(reason) => bail!("Inconclusive check for rule {rule}: {reason}"),
        }
    }

    Ok(plan)
}
