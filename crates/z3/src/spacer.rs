use crate::fixedpoint::Program;
use crate::{Answer, Z3, native};
use anyhow::Result;

impl Z3 {
    pub async fn query(&self, source: &str, qgen: bool) -> Result<Answer<()>> {
        let source = source.to_owned();

        let answer = native::run(self.budget, move || {
            let (program, query) = Program::original(&source)?;
            program.configure(qgen, false)?;
            program.query(&query)
        })
        .await?;

        Ok(answer.unwrap_or_else(|| Answer::Unknown("Wall-clock budget exhausted".into())))
    }
}
