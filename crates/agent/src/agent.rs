use crate::check_lemmas::{CheckLemmas, LemmaBatch};
use crate::{AgentConfig, Provider, model};
use anyhow::{Context, Result, ensure};
use inductir_protocol::Interpretation;
use inductir_verifier::{Problem, Solver};
use rig_agent::agent::{
    AgentBuilder, AgentHook, HookContext, ModelHandle, ModelTurnAction, ModelTurnFinished,
    OutputMode,
};
use rig_core::message::{AssistantContent, ToolChoice};
use std::fmt::Write as _;
use std::sync::Arc;

const INSTRUCTIONS: &str = "Prove the fixedpoint query unreachable with Z3 Spacer.
Read the Horn rules to identify the states that can reach the queried relation. Use any supplied
LLVM IR to understand control flow and memory updates. Derive invariants for the relations along
those paths. Every fact must hold at initialization and be preserved by every rule deriving its
relation. Check these conditions against the Horn clauses, which define the verification problem.

Use the exact declared predicate name and at most one Boolean SMT-LIB expression per predicate.
Name its formal arguments arg0, arg1, ... in signature order and combine facts with (and ...).
Use Bool, linear integer arithmetic, and integer arrays as declared. For example, if arg0 is an
array and arg1 is the length of its initialized zero prefix, express that fact as
(forall ((i Int)) (=> (and (<= 0 i) (< i arg1)) (= (select arg0 i) 0))).
Use only predicate arguments and locally bound variables.

Call check_lemmas with a candidate batch before finalizing when turns permit. Omitted predicates
are interpreted as true during induction, so include mutually supporting lemmas in the same call.
If a rule fails, inspect its premises and head, revise the batch, and check again. An inconclusive
check supplies no proof. Each check is independent. A successful check establishes induction only.
Reserve a turn for final_result and submit the complete chosen batch, or an empty list to run
Spacer on the original problem.";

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

    pub async fn propose(
        &self,
        smtlib: &str,
        llvm_ir: Option<&str>,
        solver: Arc<Solver>,
    ) -> Result<Vec<Interpretation>> {
        let problem = Problem::parse("agent", smtlib.to_owned())?;

        self.propose_for_problem(Arc::new(problem), llvm_ir, solver)
            .await
    }

    pub async fn propose_for_problem(
        &self,
        problem: Arc<Problem>,
        llvm_ir: Option<&str>,
        solver: Arc<Solver>,
    ) -> Result<Vec<Interpretation>> {
        ensure!(
            !solver.remaining().is_zero(),
            "Agent request has no time remaining"
        );
        let prompt = render_prompt(problem.source(), llvm_ir)?;

        let mut builder = AgentBuilder::from_model_handle(self.model.clone())
            .preamble(&format!(
                "{INSTRUCTIONS} Total model turns: {}.",
                self.max_turns
            ))
            .tool(CheckLemmas {
                problem,
                solver: Arc::clone(&solver),
            })
            .add_hook(RequireToolCall)
            .tool_choice(ToolChoice::Required)
            .output_schema::<LemmaBatch>()
            .output_mode(OutputMode::Tool);

        if self.provider == Provider::Anthropic {
            builder = builder.max_tokens(2048);
        }

        let agent = builder.build();
        let run = agent.runner(prompt).max_turns(self.max_turns).run();

        let response = tokio::time::timeout(solver.remaining(), run)
            .await
            .context("Agent request timed out")?
            .context("Agent could not submit lemmas")?;

        let batch: LemmaBatch =
            serde_json::from_str(&response.output).context("Invalid final lemma batch")?;

        Ok(batch.lemmas)
    }
}

// Rig also accepts schema-shaped text in tool output mode. Require a tool call on
// every turn so a provider cannot silently bypass the submission protocol.
struct RequireToolCall;

impl AgentHook for RequireToolCall {
    async fn on_model_turn_finished(
        &self,
        _: &HookContext,
        turn: ModelTurnFinished<'_>,
    ) -> ModelTurnAction {
        if turn
            .content
            .iter()
            .any(|part| matches!(part, AssistantContent::ToolCall(_)))
        {
            return ModelTurnAction::Continue;
        }

        ModelTurnAction::stop("Expected a check_lemmas or final_result tool call")
    }
}

fn render_prompt(smtlib: &str, llvm_ir: Option<&str>) -> Result<String> {
    let mut prompt = String::new();

    if let Some(ir) = llvm_ir {
        writeln!(prompt, "LLVM IR\n\n```llvm\n{}\n```\n", ir.trim_end())?;
    }

    writeln!(
        prompt,
        "Horn clauses\n\n```smt2\n{}\n```",
        smtlib.trim_end()
    )?;

    Ok(prompt)
}
