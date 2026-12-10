use crate::check_lemmas::CheckLemmas;
use crate::get_ir::GetIr;
use crate::get_smt::GetSmt;
use crate::run_solver::{FinishUnknown, RunSolver};
use crate::{AgentConfig, Provider, model};
use anyhow::{Context, Result, bail};
use inductir_protocol::VerificationStatus;
use inductir_verifier::{Problem, QueryRun, Solver};
use rig_agent::agent::{
    AgentBuilder, AgentHook, HookContext, ModelHandle, ModelTurnAction, ModelTurnFinished,
    ToolResultAction, ToolResultEvent,
};
use rig_agent::completion::PromptError;
use rig_core::message::{AssistantContent, ToolChoice};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

const INSTRUCTIONS: &str = "Prove as many individual fixedpoint targets unreachable as possible with Z3 Spacer.
Start with get_smt({}) when there is time for a read and a solver call. It returns the rules leading
to the query. Read more predicates together if needed. When available, use get_ir for specific
functions whose control flow or memory updates need clarification. Derive invariants for the
relations along those paths. Every fact must hold at initialization and be preserved by every rule deriving its
relation. Check these conditions against the Horn clauses, which define the verification problem.

Use the exact declared predicate name and at most one Boolean SMT-LIB expression per predicate.
Name its formal arguments arg0, arg1, ... in signature order and combine facts with (and ...).
Use SMT-LIB operations matching the declared sorts. For example, if arg0 is an
array and arg1 is the length of its initialized zero prefix, express that fact as
(forall ((i Int)) (=> (and (<= 0 i) (< i arg1)) (= (select arg0 i) 0))).
Use only predicate arguments and locally bound variables.

Use run_solver with the complete candidate batch to prove the pending queries together. An empty batch
runs Spacer on the original problem. Omitted predicates are unconstrained during induction,
so include mutually supporting lemmas together. Each call checks its supplied batch and retains all previously proved queries.
You can use check_lemmas to check induction separately. SAFE from run_solver ends verification.
When a batch fails induction on a rule, read it with get_smt using the reported rule_id.
Identify which part of the head lemma does not follow from the guards and the current premise lemmas.
Use the rule's argument bindings and updates to express the missing fact on the predecessor predicates.
Read their defining rules with get_smt using predicates. Follow the fact backwards along each incoming
edge until a guard, assignment, or initialization establishes it. At loop headers check both entry
and back edges. If a reachable predecessor can violate the fact, revise it. Otherwise keep the target lemma,
combine the supporting facts with the existing lemmas, and recheck the complete batch with check_lemmas.
Use the next failing rule to continue this process, then call run_solver with the verified batch.

If run_solver returns UNKNOWN because of a timeout or resource limit, use check_lemmas to verify
the batch if its inductiveness is still unknown. For an inductive batch, inspect an unresolved
target's incoming rule. Identify the fact that would exclude the error and check whether it is
present at the immediate predecessor. If you already proved that fact upstream, carry it forward
through the intervening predicates, translating their arguments at each step. Check the extended
batch, then retry run_solver.

A rule-N target tests the entire body of that incoming rule. Inspect it using get_smt with rule_id.
Read the status of each target in the tool result. PROVED and REACHABLE_IN_CHC are settled
for this run. A reachable target explains only its own result. Continue with every UNKNOWN
or PENDING target even when the program verdict is already UNKNOWN. Read their defining rules
with get_smt, revise the batch and call run_solver again. Keep making proof attempts while time
and model turns remain. After a timeout, resource limit, or rejected candidate, try a different
supporting fact or proof path. Reserve finish_unknown for settled targets or for explicit evidence
contradicting unreachability for every remaining target, such as a feasible derivation from the
initial Horn facts to the error. Give that evidence for each target when stopping early.";

pub struct Agent {
    model: ModelHandle,
    provider: Provider,
    max_turns: usize,
}

impl Agent {
    pub fn new(config: AgentConfig) -> Result<Self> {
        config.validate()?;
        let provider = config.provider;
        let max_turns = config.max_turns;
        let model = model::connect(config)?;

        Ok(Self {
            model,
            provider,
            max_turns,
        })
    }

    pub async fn verify(
        &self,
        smtlib: &str,
        llvm_ir: Option<&str>,
        solver: Arc<Solver>,
        qgen: bool,
    ) -> Result<(VerificationStatus, String)> {
        let problem = Problem::parse("agent", smtlib.to_owned())?;

        self.verify_for_problem(Arc::new(problem), llvm_ir, solver, qgen)
            .await
    }

    pub async fn verify_for_problem(
        &self,
        problem: Arc<Problem>,
        llvm_ir: Option<&str>,
        solver: Arc<Solver>,
        qgen: bool,
    ) -> Result<(VerificationStatus, String)> {
        let (status, reason, _) = self
            .verify_with_counts(problem, llvm_ir, solver, qgen)
            .await?;

        Ok((status, reason))
    }

    pub async fn verify_with_counts(
        &self,
        problem: Arc<Problem>,
        llvm_ir: Option<&str>,
        solver: Arc<Solver>,
        qgen: bool,
    ) -> Result<(VerificationStatus, String, (usize, usize))> {
        let queries = Arc::new(QueryRun::new(problem.source())?);
        let smt = GetSmt::new(Arc::clone(&problem));
        let ir = llvm_ir.and_then(|ir| GetIr::new(ir, problem.task().entry_point.as_deref()));
        let mut prompt = smt.summary();

        if let Some(ir) = &ir {
            prompt.push('\n');
            prompt.push_str(&ir.summary(smt.predicates()));
        }

        let verdict = Arc::new(OnceLock::new());
        let turns_left = Arc::new(AtomicUsize::new(self.max_turns));

        let mut builder = AgentBuilder::from_model_handle(self.model.clone())
            .preamble(&format!(
                "{INSTRUCTIONS} Total model turns: {}.",
                self.max_turns
            ))
            .tool(CheckLemmas {
                problem: Arc::clone(&problem),
                solver: Arc::clone(&solver),
            })
            .tool(RunSolver {
                qgen,
                turns_left: Arc::clone(&turns_left),
                queries: Arc::clone(&queries),
                solver: Arc::clone(&solver),
            })
            .tool(FinishUnknown)
            .tool(smt)
            .add_hook(VerificationHook {
                verdict: Arc::clone(&verdict),
                turns_left,
                max_turns: self.max_turns,
            })
            .tool_choice(ToolChoice::Required);

        if let Some(ir) = ir {
            builder = builder.tool(ir);
        }

        if self.provider == Provider::Anthropic {
            builder = builder.max_tokens(2048);
        }

        let agent = builder.build();
        let run = agent.runner(prompt).max_turns(self.max_turns).run();

        let result = match solver.remaining() {
            Some(limit) => tokio::time::timeout(limit, run).await,
            None => Ok(run.await),
        };

        let counts = queries.counts();

        if counts.0 == counts.1 {
            return Ok((
                VerificationStatus::Safe,
                "All queries proved unreachable".into(),
                counts,
            ));
        }

        if let Some(result) = verdict.get() {
            let (status, reason) = result;
            return Ok((*status, reason.clone(), counts));
        }

        match result {
            Err(_) => Ok((
                VerificationStatus::Unknown,
                "Wall-clock budget exhausted".into(),
                counts,
            )),
            Ok(Err(PromptError::MaxTurnsError { max_turns, .. })) => Ok((
                VerificationStatus::Unknown,
                format!("Model turn limit reached ({max_turns})"),
                counts,
            )),
            Ok(Err(error)) => Err(error).context("Agent verification failed"),
            Ok(Ok(_)) => bail!("Agent finished without a verification verdict"),
        }
    }
}

struct VerificationHook {
    verdict: Arc<OnceLock<(VerificationStatus, String)>>,
    turns_left: Arc<AtomicUsize>,
    max_turns: usize,
}

impl AgentHook for VerificationHook {
    async fn on_tool_result(
        &self,
        _: &HookContext,
        event: ToolResultEvent<'_>,
    ) -> ToolResultAction {
        if let Some(verdict) = event.tool_context.result::<(VerificationStatus, String)>() {
            self.verdict.get_or_init(|| verdict.clone());
            return ToolResultAction::stop("Verification finished");
        }

        ToolResultAction::Keep
    }

    async fn on_model_turn_finished(
        &self,
        _: &HookContext,
        turn: ModelTurnFinished<'_>,
    ) -> ModelTurnAction {
        self.turns_left
            .store(self.max_turns.saturating_sub(turn.turn), Ordering::Relaxed);

        if turn
            .content
            .iter()
            .any(|part| matches!(part, AssistantContent::ToolCall(_)))
        {
            return ModelTurnAction::Continue;
        }

        ModelTurnAction::stop("Expected a tool call")
    }
}
