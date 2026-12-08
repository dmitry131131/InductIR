use crate::context_page::PAGE_BYTES;
use inductir_protocol::Interpretation;
use inductir_verifier::{Problem, Solver};
use rig_agent::tool::{Tool, ToolContext};
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;

#[derive(Deserialize, JsonSchema)]
pub(crate) struct LemmaBatch {
    pub lemmas: Vec<Interpretation>,
}

pub(crate) struct CheckLemmas {
    pub problem: Arc<Problem>,
    pub solver: Arc<Solver>,
}

impl Tool for CheckLemmas {
    const NAME: &'static str = "check_lemmas";
    type Args = LemmaBatch;
    type Output = String;
    type Error = Infallible;

    fn description(&self) -> String {
        "Check one or more predicate lemmas together for induction against the original Horn rules. Each call checks only its supplied batch.".into()
    }

    fn parameters(&self) -> serde_json::Value {
        schema_for!(LemmaBatch).into()
    }

    async fn call(&self, _: &mut ToolContext, batch: LemmaBatch) -> Result<String, Infallible> {
        if batch.lemmas.is_empty() {
            return Ok("Supply at least one lemma to check.".into());
        }

        let result = self.solver.check_lemmas(&self.problem, &batch.lemmas).await;

        match result {
            Ok(()) => Ok("Verified: the proposed batch is inductive.".into()),
            Err(error) => {
                let mut feedback = format!("Batch not verified: {error:#}");

                if feedback.len() > PAGE_BYTES {
                    feedback.truncate(feedback.floor_char_boundary(PAGE_BYTES));
                    feedback
                        .push_str("\nDiagnostic truncated. Read the indicated rule with get_smt.");
                }

                Ok(feedback)
            }
        }
    }
}
