use crate::check_lemmas::LemmaBatch;
use crate::context_page::bounded_diagnostic;
use inductir_protocol::VerificationStatus;
use inductir_verifier::{QueryOutcome, QueryRun, Solver};
use rig_agent::tool::{Tool, ToolContext};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use std::convert::Infallible;
use std::fmt::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) struct RunSolver {
    pub queries: Arc<QueryRun>,
    pub solver: Arc<Solver>,
    pub qgen: bool,
    pub turns_left: Arc<AtomicUsize>,
}

impl Tool for RunSolver {
    const NAME: &'static str = "run_solver";
    type Args = LemmaBatch;
    type Output = String;
    type Error = Infallible;

    fn description(&self) -> String {
        "Check every unresolved target with this lemma batch. An empty batch runs baseline. Returns each target and its cumulative status. Continue proving UNKNOWN and PENDING targets.".into()
    }

    fn parameters(&self) -> serde_json::Value {
        schema_for!(LemmaBatch).into()
    }

    async fn call(&self, ctx: &mut ToolContext, batch: LemmaBatch) -> Result<String, Infallible> {
        let turns_left = self.turns_left.load(Ordering::Relaxed);
        let remaining = self.solver.remaining();

        let budget = if turns_left == 0 {
            remaining
        } else {
            remaining.map(|d| d / 2)
        };

        let attempt = self
            .solver
            .run_queries(Arc::clone(&self.queries), &batch.lemmas, self.qgen, budget)
            .await;

        let outcomes = self.queries.outcomes();
        let total = outcomes.len();
        let proved = outcomes
            .values()
            .filter(|s| **s == QueryOutcome::Proved)
            .count();
        let unresolved = outcomes.values().filter(|s| s.needs_proof()).count();
        let mut progress = format!("Proved queries: {proved}/{total}");

        for (name, outcome) in outcomes {
            let label = match outcome {
                QueryOutcome::Proved => "PROVED",
                QueryOutcome::Reachable => "REACHABLE_IN_CHC",
                QueryOutcome::Pending => "PENDING",
                QueryOutcome::Unknown(reason) => {
                    write!(progress, "\n{name}: UNKNOWN ({reason})").unwrap();
                    continue;
                }
            };

            write!(progress, "\n{name}: {label}").unwrap();
        }

        if proved == total {
            ctx.insert_result((VerificationStatus::Safe, progress.clone()));
            return Ok(format!("SAFE. {progress}"));
        }

        let reason = match attempt {
            Ok((_, reason)) => reason,
            Err(error) => format!("{error:#}"),
        };

        let feedback = bounded_diagnostic(format!("UNKNOWN: {reason}"));

        let next = if unresolved == 0 {
            "All targets are settled. Call finish_unknown with the CHC reachability result."
        } else {
            "Continue with UNKNOWN and PENDING targets."
        };

        let deadline = self
            .solver
            .remaining()
            .map_or_else(String::new, |d| format!(", {} ms", d.as_millis()));

        Ok(format!(
            "{feedback}\n{progress}\n{next}\nRemaining: {turns_left} model turns{deadline}."
        ))
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct UnknownReason {
    reason: String,
}

pub(crate) struct FinishUnknown;

impl Tool for FinishUnknown {
    const NAME: &'static str = "finish_unknown";
    type Args = UnknownReason;
    type Output = String;
    type Error = Infallible;

    fn description(&self) -> String {
        "End verification when all targets are settled or you have explicit evidence contradicting unreachability for every remaining target. Cite that evidence. Continue proof attempts after solver timeouts or resource limits.".into()
    }

    fn parameters(&self) -> serde_json::Value {
        schema_for!(UnknownReason).into()
    }

    async fn call(&self, ctx: &mut ToolContext, args: UnknownReason) -> Result<String, Infallible> {
        let reason = args.reason.trim();

        if reason.is_empty() {
            return Ok("Supply a reason for finishing with UNKNOWN.".into());
        }

        ctx.insert_result((VerificationStatus::Unknown, reason.to_owned()));
        Ok("UNKNOWN".into())
    }
}
