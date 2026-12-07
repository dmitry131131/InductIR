# inductir_agent

`Agent::new` takes an `AgentConfig` with an API base URL, optional API key, provider, and model name. Include the API prefix in `base_url`, such as `https://api.openai.com/v1` or `https://api.anthropic.com/v1`.

`Agent::propose` sends a `VerificationTask` to the selected model through Rig. Its extractor uses `OutputMode::Tool` and reads candidate predicate interpretations from the `submit` tool call. Use a model that supports function calling. `openai` and `openai-compatible` use Chat Completions. `anthropic` uses the Messages API.
