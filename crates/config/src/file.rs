use crate::AgentConfig;
use anyhow::{Context, Result, anyhow};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub agent: AgentConfig,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let contents = fs::read_to_string(path)
            .with_context(|| format!("Cannot read configuration {}", path.display()))?;

        Self::from_toml(&contents)
            .with_context(|| format!("Invalid configuration {}", path.display()))
    }

    pub fn from_toml(contents: &str) -> Result<Self> {
        let config: Self =
            toml::from_str(contents).map_err(|error| anyhow!("{}", error.message()))?;

        config.agent.validate()?;
        Ok(config)
    }
}
