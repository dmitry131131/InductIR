use crate::output::{Counterexample, VerificationResult, WitnessInputs, WitnessSource};
use crate::prepared;
use anyhow::Result;
use inductir_protocol::VerificationStatus;
use inductir_verifier::{ConcreteReplay, SeaHorn, Solver, SolverAnswer};
use std::path::Path;
use std::time::Instant;

pub async fn verify(
    solver: &Solver,
    task: &Path,
    qgen: bool,
    input: Option<i32>,
    sea: &SeaHorn,
) -> Result<VerificationResult> {
    let (problem, metadata) = prepared::load(task).await?;
    let start = Instant::now();
    let solver_result = solver.reachability(&problem, qgen).await?;

    let should_replay =
        matches!(solver_result, SolverAnswer::Sat) && !metadata.frontend_command.is_empty();

    let (mut status, mut reason) = solver_result.reachability_verdict();
    let mut counterexample = None;

    if should_replay {
        let budget = solver.timeout.saturating_sub(start.elapsed());
        let raw = task.join("original.bc");
        let replay = ConcreteReplay::new(&raw, &metadata.input_digest);

        let (source, result) = match input {
            Some(value) => (
                WitnessSource::Manual,
                replay
                    .with_input(value, budget)
                    .await
                    .map(|confirmed| (confirmed, vec![value])),
            ),
            None => (
                WitnessSource::SeaHorn,
                replay.with_witness(sea, budget).await,
            ),
        };

        match result {
            Ok((true, values)) => {
                status = VerificationStatus::Unsafe;
                reason = "Concrete execution reached __VERIFIER_error".into();

                let inputs = match values.as_slice() {
                    [value] => WitnessInputs::NdInt(*value),
                    _ => WitnessInputs::NdIntSequence(values),
                };

                counterexample = Some(Counterexample {
                    source,
                    input_digest: metadata.input_digest,
                    error: "__VERIFIER_error",
                    inputs,
                });
            }
            Ok((false, values)) => {
                reason =
                    format!("Concrete execution with nd_int inputs {values:?} returned normally");
            }
            Err(error) => {
                reason = format!("Concrete replay unconfirmed: {error:#}");
            }
        }
    }

    Ok(VerificationResult::Baseline {
        status,
        reason,
        solver_result,
        task_id: metadata.task_id,
        chc_digest: metadata.chc_digest,
        qgen,
        counterexample,
    })
}
