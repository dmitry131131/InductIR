use anyhow::{Context, Error, Result, bail};
use garde::Validate;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer};
use std::str::FromStr;
use url::Url;

#[derive(Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct AgentConfig {
    #[serde(deserialize_with = "expand")]
    #[garde(custom(http_base_url))]
    pub base_url: String,
    #[serde(default, deserialize_with = "expand_optional")]
    #[garde(inner(custom(non_blank)))]
    pub api_key: Option<String>,
    #[serde(deserialize_with = "expand_provider")]
    #[garde(skip)]
    pub provider: Provider,
    #[serde(deserialize_with = "expand")]
    #[garde(custom(non_blank))]
    pub model: String,
    #[serde(default = "default_max_turns")]
    #[garde(range(min = 1))]
    pub max_turns: usize,
}

fn default_max_turns() -> usize {
    6
}

impl AgentConfig {
    pub fn validate(&self) -> Result<()> {
        Validate::validate(self).context("Invalid agent configuration")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    OpenAi,
    OpenAiCompatible,
    Anthropic,
}

impl FromStr for Provider {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "openai" => Ok(Self::OpenAi),
            "openai-compatible" => Ok(Self::OpenAiCompatible),
            "anthropic" => Ok(Self::Anthropic),
            _ => bail!("Expected openai, openai-compatible, or anthropic"),
        }
    }
}

fn expand<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let value = String::deserialize(deserializer)?;

    let expanded = shellexpand::env(&value).map_err(|error| {
        D::Error::custom(format_args!(
            "Cannot read environment variable {:?}",
            error.var_name
        ))
    })?;

    Ok(expanded.into_owned())
}

fn expand_optional<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    expand(deserializer).map(Some)
}

fn expand_provider<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Provider, D::Error> {
    expand(deserializer)?.parse().map_err(D::Error::custom)
}

fn http_base_url(value: &str, _: &()) -> garde::Result {
    const ERROR: &str = "Expected an HTTP(S) base URL without credentials, query, or fragment";
    let url = Url::parse(value).map_err(|_| garde::Error::new(ERROR))?;

    if !matches!(url.scheme(), "http" | "https")
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(garde::Error::new(ERROR));
    }

    Ok(())
}

fn non_blank(value: &str, _: &()) -> garde::Result {
    if value.trim().is_empty() {
        return Err(garde::Error::new("Must not be blank"));
    }

    Ok(())
}
