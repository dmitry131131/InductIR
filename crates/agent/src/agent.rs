use crate::{AgentConfig, Provider, model};
use anyhow::{Context, Result, ensure};
use inductir_protocol::Interpretation;
use rig_agent::agent::ModelHandle;
use rig_agent::extractor::ExtractorBuilder;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::time::Duration;

const INSTRUCTIONS: &str = "Propose inductive lemmas for the constrained Horn clauses. \
When LLVM IR is provided, use its control flow and memory operations to infer facts about the relations. \
Use the exact predicate names declared in the Horn clauses. Each lemma is one Boolean SMT-LIB expression. \
Refer to the predicate's arguments as arg0, arg1, and so on, in signature order. \
Preserve all reachable states and propose at most one lemma per predicate. \
Submit an empty lemma list if you have no proposals.";

pub struct Agent {
    model: ModelHandle,
    provider: Provider,
}

impl Agent {
    pub fn new(config: AgentConfig) -> Result<Self> {
        config.validate()?;
        let provider = config.provider;
        let model = model::connect(config)?;

        Ok(Self { model, provider })
    }

    pub async fn propose(
        &self,
        smtlib: &str,
        llvm_ir: Option<&str>,
        timeout: Duration,
    ) -> Result<Vec<Interpretation>> {
        ensure!(!timeout.is_zero(), "Agent request has no time remaining");
        let prompt = render_prompt(smtlib, llvm_ir)?;

        // Rig's Extractor selects OutputMode::Tool and requires a call to its submit tool.
        let mut builder = ExtractorBuilder::<LemmaOutput>::from_model_handle(self.model.clone())
            .preamble(INSTRUCTIONS);

        if self.provider == Provider::Anthropic {
            builder = builder.max_tokens(2048);
        }

        let extractor = builder.build();

        let output = tokio::time::timeout(timeout, extractor.extract(prompt))
            .await
            .context("Agent request timed out")?
            .context("Agent could not submit lemmas")?;

        Ok(output.lemmas)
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

#[derive(Deserialize, Serialize, JsonSchema)]
struct LemmaOutput {
    lemmas: Vec<Interpretation>,
}
