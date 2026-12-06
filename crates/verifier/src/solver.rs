use crate::Problem;
use crate::chc::CandidatePlan;
use anyhow::Result;
use inductir_protocol::{CandidateSet, CheckFeedback, Decision, VerificationStatus};
use inductir_z3::{Answer, Z3};
use serde::de::{IntoDeserializer, value};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::time::Duration;

pub struct Solver {
    pub timeout: Duration,
    pub rlimit: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SolverAnswer {
    Sat,
    Unsat,
    Unknown(#[serde(skip, default = "unknown_reason")] String),
}

fn unknown_reason() -> String {
    "Z3 returned unknown".into()
}

impl FromStr for SolverAnswer {
    type Err = value::Error;

    fn from_str(token: &str) -> Result<Self, Self::Err> {
        Self::deserialize(token.into_deserializer())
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

    pub async fn check(
        &self,
        problem: &Problem,
        candidate: &CandidateSet,
    ) -> Result<CheckFeedback> {
        let task = problem.task();
        let z3 = Z3::new(self.timeout, self.rlimit);

        let mut feedback = CheckFeedback {
            task_id: task.task_id.clone(),
            candidate_id: candidate.candidate_id.clone(),
            decision: Decision::Rejected,
            reason: String::new(),
            checked: 0,
            failed: None,
            model: None,
        };

        let plan = match CandidatePlan::build(problem, candidate) {
            Ok(plan) => plan,
            Err(error) => {
                feedback.reason = format!("{error:#}");
                return Ok(feedback);
            }
        };

        for check in plan.obligations {
            let answer = z3.check(&plan.prelude, &check.assertion).await?;

            feedback.checked += 1;

            match answer {
                Answer::Unsat => continue,
                Answer::Sat(model) => {
                    feedback.reason = "Satisfiable proof obligation".into();
                    feedback.model = model;
                }
                Answer::Unknown(reason) => {
                    feedback.decision = Decision::Inconclusive;
                    feedback.reason = reason;
                }
            }

            feedback.failed = Some(check);
            return Ok(feedback);
        }

        feedback.decision = Decision::Accepted;
        feedback.reason = "Every original rule and the error query passed".into();
        Ok(feedback)
    }
}
