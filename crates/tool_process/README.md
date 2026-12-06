# inductir_tool_process

Runs a Tokio command and captures stdout and stderr as UTF-8, with a 2 MiB limit per stream. If the child exceeds its wall-clock timeout, `run` kills it and returns `Ok(None)`. A completed child returns an `Output` with its success flag and both streams.
