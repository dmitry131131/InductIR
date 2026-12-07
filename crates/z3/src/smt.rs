use crate::{Answer, Z3, native};
use anyhow::Result;
use z3::{SatResult, Solver};

impl Z3 {
    pub async fn check(&self, prelude: &str, assertion: &str) -> Result<Answer<()>> {
        let script = format!("{prelude}(assert {assertion})\n");

        let answer = native::run(self.budget, move || {
            let solver = Solver::new();
            solver.load_smtlib2(script)?;

            Ok(match solver.check() {
                SatResult::Unsat => Answer::Unsat,
                SatResult::Sat => Answer::Sat(()),
                SatResult::Unknown => Answer::Unknown(
                    solver
                        .get_reason_unknown()
                        .unwrap_or_else(|| "Z3 returned unknown".into()),
                ),
            })
        })
        .await?;

        Ok(answer.unwrap_or_else(|| Answer::Unknown("Wall-clock budget exhausted".into())))
    }
}
