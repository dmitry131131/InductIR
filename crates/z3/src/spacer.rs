use crate::{Answer, QueryRun, Z3};
use anyhow::Result;
use std::sync::Arc;

impl Z3 {
    pub async fn query(&self, source: &str, qgen: bool) -> Result<Answer<()>> {
        let run = Arc::new(QueryRun::new(source)?);
        self.query_pending(run, &[], qgen, self.remaining()).await
    }
}
