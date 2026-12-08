# inductir_agent

`Agent::new` takes an `AgentConfig` with an API base URL, optional API key, provider, and model name. Include the API prefix in `base_url`, such as `https://api.openai.com/v1` or `https://api.anthropic.com/v1`.

`Agent::propose` starts with the query, the number of rules that contribute to it, and a short list of predicate and LLVM function names. Callers with a parsed `Problem` can use `Agent::propose_for_problem`. Both methods take an `Arc<Solver>` for the current verification so the model and its tools share the caller’s deadline.

`get_smt({})` reads Horn rules in breadth-first order from the query. A request can select several predicates by name or one rule by its reported ID. Each predicate’s first occurrence in a selection includes its signature and the total number of rules defining it. Each formula is prefixed by its rule ID. When LLVM function definitions are available, `get_ir` reads the default function or a batch of named functions. It also supports listing function names. Both tools return up to 12 KiB of content per page and give a continuation cursor when more is available.

The model can call `check_lemmas` to test a batch of predicate interpretations on the original Horn clauses and revise it using the verifier’s feedback. Each trial is independent. The `final_result` tool selects the complete batch for the hybrid solver to verify and use with Spacer. Use a model that supports function calling. `openai` and `openai-compatible` use Chat Completions. `anthropic` uses the Messages API.
