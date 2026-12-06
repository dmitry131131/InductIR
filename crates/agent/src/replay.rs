use anyhow::{Context, Result, ensure};
use inductir_protocol::CandidateSet;
use tokio::io::{AsyncRead, AsyncReadExt};

pub async fn read_candidate(input: impl AsyncRead + Unpin) -> Result<CandidateSet> {
    const LIMIT: u64 = 256 * 1024;
    let mut limited = input.take(LIMIT + 1);
    let mut bytes = Vec::new();
    limited.read_to_end(&mut bytes).await?;

    ensure!(
        bytes.len() as u64 <= LIMIT,
        "Candidate exceeds the size limit"
    );

    serde_json::from_slice(&bytes).context("Invalid candidate JSON")
}
