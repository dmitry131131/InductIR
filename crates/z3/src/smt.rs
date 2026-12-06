use crate::{Answer, Z3, native};
use anyhow::Result;
use z3::{Model, SatResult, Solver};
use z3_sys::{AstPrintMode, Z3_set_ast_print_mode};

const MAX_MODEL_BYTES: usize = 2 * 1024 * 1024;

impl Z3 {
    pub async fn check(&self, prelude: &str, assertion: &str) -> Result<Answer<Option<String>>> {
        let script = format!("{prelude}(assert {assertion})\n");

        let answer = native::run(self.budget, move || {
            let solver = Solver::new();
            solver.load_smtlib2(script)?;

            Ok(match solver.check() {
                SatResult::Unsat => Answer::Unsat,
                SatResult::Sat => {
                    let model = solver
                        .get_model()
                        .map(smtlib_model)
                        .filter(|text| text.len() <= MAX_MODEL_BYTES);

                    Answer::Sat(model)
                }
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

fn smtlib_model(model: Model) -> String {
    let context = z3::Context::thread_local();

    // The model belongs to the current call's private context.
    unsafe { Z3_set_ast_print_mode(context.get_z3_context(), AstPrintMode::Smtlib2Compliant) };
    format!("(\n{model}\n)")
}
