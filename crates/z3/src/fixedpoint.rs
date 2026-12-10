use crate::Answer;
use crate::horn::{body, declaration, kind_code};
use anyhow::{Context as _, Result, bail, ensure};
use std::ffi::{CStr, CString};
use z3::ast::{Ast, Bool, Dynamic};
use z3::{AstKind, Context, DeclKind};
use z3_sys::*;

// The high-level Fixedpoint wrapper does not expose get_rules or get_assertions.
// Own the handle and retain every returned AST before releasing its vector.
pub(crate) struct Program {
    ctx: Context,
    fp: Z3_fixedpoint,
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe { Z3_fixedpoint_dec_ref(self.ctx.get_z3_context(), self.fp) }
    }
}

pub(crate) fn checked(ctx: Z3_context) -> Result<()> {
    let code = unsafe { Z3_get_error_code(ctx) };

    if code != ErrorCode::Ok {
        let message = unsafe { Z3_get_error_msg(ctx, code) };
        ensure!(!message.is_null(), "Z3 failed: {code:?}");
        let message = unsafe { CStr::from_ptr(message) };
        bail!("{}", message.to_string_lossy());
    }

    Ok(())
}

pub(crate) fn vector(ctx: &Context, value: Option<Z3_ast_vector>) -> Result<Vec<Dynamic>> {
    let c = ctx.get_z3_context();
    checked(c)?;
    let v = value.context("Z3 returned no AST vector")?;

    // Each Dynamic takes its own reference. The vector owns its elements until then.
    unsafe {
        Z3_ast_vector_inc_ref(c, v);

        let terms = (0..Z3_ast_vector_size(c, v))
            .map(|i| Dynamic::wrap(ctx, Z3_ast_vector_get(c, v, i).unwrap()))
            .collect();

        Z3_ast_vector_dec_ref(c, v);
        Ok(terms)
    }
}

impl Program {
    pub(crate) fn parse(source: &str) -> Result<(Self, Vec<Dynamic>)> {
        // Z3 prints fixedpoint parse diagnostics on the regular SMT-LIB channel.
        let source = CString::new(format!(
            "(set-option :regular-output-channel \"stderr\")\n{source}"
        ))?;
        let ctx = Context::thread_local();
        let c = ctx.get_z3_context();
        let fp = unsafe { Z3_mk_fixedpoint(c) }.context("Cannot create Z3 fixedpoint")?;
        unsafe { Z3_fixedpoint_inc_ref(c, fp) };
        let program = Self { ctx, fp };

        let queries = vector(&program.ctx, unsafe {
            Z3_fixedpoint_from_string(c, fp, source.as_ptr())
        })?;

        let assertions = vector(&program.ctx, unsafe { Z3_fixedpoint_get_assertions(c, fp) })?;
        ensure!(
            assertions.is_empty(),
            "Background assertions are unsupported by Spacer"
        );
        Ok((program, queries))
    }

    pub(crate) fn rules(&self) -> Result<Vec<Dynamic>> {
        vector(&self.ctx, unsafe {
            Z3_fixedpoint_get_rules(self.ctx.get_z3_context(), self.fp)
        })
    }

    pub(crate) fn rule_target(&self, formula: &Dynamic, number: u32) -> Result<Dynamic> {
        // Integer symbols are disjoint from user-declared SMT-LIB identifiers.
        let target = Bool::new_const(number);
        let mut rule = formula.clone();
        let mut binders = Vec::new();

        while rule.kind() == AstKind::Quantifier {
            binders.push(rule.clone());
            rule = body(&rule);
        }

        // Replace only the head: the same predicate can occur in the body.
        let mut copy = if kind_code(&rule) == Some(DeclKind::Implies as u32) {
            rule.nth_child(0)
                .unwrap()
                .as_bool()
                .unwrap()
                .implies(&target)
        } else {
            target.clone()
        };

        let c = self.ctx.get_z3_context();

        for binder in binders.iter().rev() {
            let args = [copy.get_z3_ast()];

            unsafe {
                let ast = Z3_update_term(c, binder.get_z3_ast(), 1, args.as_ptr())
                    .context("Cannot rebuild quantified rule")?;
                copy = Bool::wrap(&self.ctx, ast);
            }
        }

        let target = Dynamic::from_ast(&target);

        unsafe {
            Z3_fixedpoint_register_relation(c, self.fp, declaration(&target));
            Z3_fixedpoint_add_rule(c, self.fp, copy.get_z3_ast(), None);
        }

        checked(c)?;
        Ok(target)
    }

    pub(crate) fn configure(&self, qgen: bool, covers: bool) -> Result<()> {
        let c = self.ctx.get_z3_context();

        unsafe {
            let params = Z3_mk_params(c).unwrap();
            Z3_params_inc_ref(c, params);
            let symbol = |key: &CStr| Z3_mk_string_symbol(c, key.as_ptr()).unwrap();
            Z3_params_set_symbol(c, params, symbol(c"engine"), symbol(c"spacer"));

            if covers {
                Z3_params_set_bool(c, params, symbol(c"xform.slice"), false);
            }

            if qgen {
                for (key, value) in [
                    (c"spacer.q3.use_qgen", true),
                    (c"spacer.ground_pobs", false),
                    (c"spacer.mbqi", false),
                    (c"spacer.use_euf_gen", true),
                ] {
                    Z3_params_set_bool(c, params, symbol(key), value);
                }
            }

            Z3_fixedpoint_set_params(c, self.fp, params);
            let result = checked(c);
            Z3_params_dec_ref(c, params);
            result
        }
    }

    pub(crate) fn set_timeout(&self, timeout: Option<std::time::Duration>) -> Result<()> {
        let Some(timeout) = timeout else {
            return Ok(());
        };

        let c = self.ctx.get_z3_context();

        unsafe {
            let params = Z3_mk_params(c).unwrap();
            Z3_params_inc_ref(c, params);
            let symbol = Z3_mk_string_symbol(c, c"timeout".as_ptr()).unwrap();
            let millis = timeout.as_millis().clamp(1, u32::MAX.into()) as u32;
            Z3_params_set_uint(c, params, symbol, millis);
            Z3_fixedpoint_set_params(c, self.fp, params);
            let result = checked(c);
            Z3_params_dec_ref(c, params);
            result
        }
    }

    pub(crate) fn add_cover(&self, decl: Z3_func_decl, body: &Bool) -> Result<()> {
        let c = self.ctx.get_z3_context();
        unsafe { Z3_fixedpoint_add_cover(c, self.fp, -1, decl, body.get_z3_ast()) };
        checked(c)
    }

    pub(crate) fn query(&self, query: &Dynamic) -> Result<Answer<()>> {
        let c = self.ctx.get_z3_context();
        let result = unsafe { Z3_fixedpoint_query(c, self.fp, query.get_z3_ast()) };

        match result {
            Z3_L_TRUE => Ok(Answer::Sat(())),
            Z3_L_FALSE => Ok(Answer::Unsat),
            _ => {
                let reason = match checked(c) {
                    Ok(()) => unsafe {
                        CStr::from_ptr(Z3_fixedpoint_get_reason_unknown(c, self.fp))
                            .to_string_lossy()
                            .into_owned()
                    },
                    Err(error) => {
                        let reason = error.to_string();
                        ensure!(
                            matches!(
                                reason.as_str(),
                                "canceled" | "timeout" | "max. resource limit exceeded"
                            ),
                            "Spacer query failed: {reason}"
                        );
                        reason
                    }
                };

                Ok(Answer::Unknown(reason))
            }
        }
    }
}
