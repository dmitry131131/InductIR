use crate::check_lemmas::LemmaBatch;
use crate::context_page::bounded_diagnostic;
use inductir_protocol::VerificationStatus;
use inductir_verifier::{Problem, Solver};
use rig_agent::tool::{Tool, ToolContext};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::time::timeout;

pub(crate) struct RunSolver {
    pub problem: Arc<Problem>,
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
        "Verify the original query with this complete lemma batch. An empty batch runs baseline. SAFE ends verification. UNKNOWN returns the reason for another attempt.".into()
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
            remaining / 2
        };

        let attempt = self
            .solver
            .hybrid_verdict(&self.problem, &batch.lemmas, self.qgen);

        let reason = match timeout(budget, attempt).await {
            Ok(Ok((VerificationStatus::Safe, reason))) => {
                ctx.insert_result((VerificationStatus::Safe, reason));
                return Ok("SAFE".into());
            }
            Ok(Ok((_, reason))) => reason,
            Ok(Err(error)) => format!("{error:#}"),
            Err(_) => "Solver attempt timed out".into(),
        };

        let feedback = bounded_diagnostic(format!("UNKNOWN: {reason}"));

        Ok(format!(
            "{feedback}\nRemaining: {turns_left} model turns, {} ms.",
            self.solver.remaining().as_millis()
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
        "End verification with UNKNOWN and explain what prevented a proof.".into()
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
