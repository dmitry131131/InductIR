use anyhow::Result;
use inductir_protocol::{CheckFeedback, VerificationStatus};
use inductir_verifier::SolverAnswer;
use serde::Serialize;
use tokio::io::{self, AsyncWriteExt};

#[derive(Serialize)]
pub struct Report {
    pub limits: Limits,
    #[serde(flatten)]
    pub result: VerificationResult,
}

#[derive(Serialize)]
pub struct Limits {
    pub timeout_ms: u32,
    pub rlimit: u32,
}

#[derive(Serialize)]
#[serde(tag = "mode", rename_all = "kebab-case")]
pub enum VerificationResult {
    Baseline {
        status: VerificationStatus,
        reason: String,
        solver_result: SolverAnswer,
        task_id: String,
        chc_digest: String,
        qgen: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        counterexample: Option<Counterexample>,
    },
    CheckCandidate {
        status: VerificationStatus,
        chc_digest: String,
        feedback: CheckFeedback,
    },
}

#[derive(Serialize)]
pub struct Counterexample {
    pub source: WitnessSource,
    pub input_digest: String,
    pub error: &'static str,
    #[serde(flatten)]
    pub inputs: WitnessInputs,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WitnessSource {
    Manual,
    SeaHorn,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WitnessInputs {
    NdInt(i32),
    NdIntSequence(Vec<i32>),
}

#[derive(Serialize)]
struct Diagnostic {
    error: String,
}

pub async fn print(value: &impl Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    let mut stdout = io::stdout();
    stdout.write_all(&bytes).await?;
    stdout.flush().await?;
    Ok(())
}

pub async fn print_error(error: &anyhow::Error) -> Result<()> {
    let diagnostic = Diagnostic {
        error: format!("{error:#}"),
    };

    let mut bytes = serde_json::to_vec(&diagnostic)?;
    bytes.push(b'\n');
    let mut stderr = io::stderr();
    stderr.write_all(&bytes).await?;
    stderr.flush().await?;
    Ok(())
}
