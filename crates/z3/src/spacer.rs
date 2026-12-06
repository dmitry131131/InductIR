use crate::{Answer, Z3, native};
use anyhow::{Result, ensure};
use std::ffi::CStr;
use z3::{Context, Fixedpoint, Params, SatResult};
use z3_sys::{ErrorCode, Z3_get_error_code, Z3_get_error_msg};

const QGEN: &[(&str, bool)] = &[
    ("spacer.q3.use_qgen", true),
    ("spacer.ground_pobs", false),
    ("spacer.mbqi", false),
    ("spacer.use_euf_gen", true),
];

impl Z3 {
    pub async fn query(&self, source: &str, qgen: bool) -> Result<Answer<()>> {
        let flags = if qgen { QGEN } else { &[] };
        let source = source.to_owned();

        let answer = native::run(self.budget, move || {
            let fp = Fixedpoint::new();
            let mut params = Params::new();
            params.set_symbol("engine", "spacer");

            for &(key, value) in flags {
                params.set_bool(key, value);
            }

            fp.set_params(&params)?;
            let queries = fp.load_smtlib2(&source)?;
            ensure!(queries.len() == 1, "Expected exactly one fixedpoint query");

            let query = queries.get(0);

            Ok(match fp.query(&query) {
                SatResult::Unsat => Answer::Unsat,
                SatResult::Sat => Answer::Sat(()),
                SatResult::Unknown => Answer::Unknown(unknown_reason(&fp)?),
            })
        })
        .await?;

        Ok(answer.unwrap_or_else(|| Answer::Unknown("Wall-clock budget exhausted".into())))
    }
}

fn unknown_reason(fp: &Fixedpoint) -> Result<String> {
    let context = Context::thread_local();
    let raw = context.get_z3_context();

    // Fixedpoint::query maps Z3 exceptions to Unknown. Read the context error
    // before get_reason_unknown makes another call and clears the diagnostic.
    // The context and its borrowed message are both used on the owning thread.
    let code = unsafe { Z3_get_error_code(raw) };

    if code == ErrorCode::Ok {
        return Ok(fp.get_reason_unknown());
    }

    let message = unsafe { Z3_get_error_msg(raw, code) };
    ensure!(!message.is_null(), "Spacer query failed: {code:?}");
    let message = unsafe { CStr::from_ptr(message) }.to_string_lossy();

    ensure!(
        matches!(
            message.as_ref(),
            "canceled" | "timeout" | "max. resource limit exceeded"
        ),
        "Spacer query failed: {message}"
    );

    Ok(message.into_owned())
}
