# inductir_agent

`Agent::new` takes an `AgentConfig` with an API base URL, optional API key, provider, and model name. Include the API prefix in `base_url`, such as `https://api.openai.com/v1` or `https://api.anthropic.com/v1`.

`Agent::verify` starts with the query, the number of rules that contribute to it, and a short list of predicate and LLVM function names. Callers with a parsed `Problem` can use `Agent::verify_for_problem`. Both methods take the current `Arc<Solver>` and the Spacer `qgen` setting and return the verification status and its reason.

`get_smt({})` reads Horn rules in breadth-first order from the query. A request can select several predicates by name or one rule by its reported ID. Each predicate’s first occurrence in a selection includes its signature and the total number of rules defining it. Each formula is prefixed by its rule ID. When LLVM function definitions are available, `get_ir` reads the default function or a batch of named functions. It also supports listing function names. Both tools return up to 12 KiB of content per page and give a continuation cursor when more is available.

The model can call `check_lemmas` to test induction or `run_solver` to verify the original query with a complete batch of lemmas. Each call validates its batch once and checks the remaining targets within the attempt budget. An empty batch uses baseline. Proofs accumulate across calls, including when a later batch fails validation. Proving all targets ends the run with `SAFE`. On `UNKNOWN`, the tool returns the cumulative proof count, reason and remaining budget. The model can revise the lemmas or call `finish_unknown` with its reason for stopping.

The frontend, model and tools share one wall-clock deadline. A solver attempt can use half the remaining time when further model turns are available, or the full remainder on the last turn. Exhausting the deadline or model turn limit ends the run with `UNKNOWN`.

Use a model that supports function calling. `openai` and `openai-compatible` use Chat Completions. `anthropic` uses the Messages API.
