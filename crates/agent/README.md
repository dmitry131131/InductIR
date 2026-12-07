# inductir_agent

`Agent::new` takes an `AgentConfig` with an API base URL, optional API key, provider, and model name. Include the API prefix in `base_url`, such as `https://api.openai.com/v1` or `https://api.anthropic.com/v1`.

`Agent::propose` sends the original SMT-LIB Horn clauses as text through Rig. Callers with a parsed `Problem` can use `Agent::propose_for_problem`. Both methods take an `Arc<Solver>` for the current verification so the model and its tools share the caller’s deadline. For bitcode input, the prompt starts with the LLVM IR emitted by SeaHorn during Horn export.

The model can call `check_lemmas` to test a batch of predicate interpretations on the original Horn clauses and revise it using the verifier’s feedback. Each trial is independent. The `final_result` tool selects the complete batch for the hybrid solver to verify and use with Spacer. Use a model that supports function calling. `openai` and `openai-compatible` use Chat Completions. `anthropic` uses the Messages API.
