# inductir_config

Loads the `[agent]` table from TOML with Serde and validates it with Garde. String values support `$ENV_VAR` and `${ENV_VAR}`. An unreadable environment variable causes a configuration error. The `api_key` field is optional.
