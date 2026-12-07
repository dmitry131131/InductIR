use crate::{AgentConfig, Provider};
use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{Client, redirect};
use rig_agent::agent::ModelHandle;
use rig_core::client::{CompletionClient, Nothing};
use rig_core::providers::{anthropic, llamafile, openai};

pub(crate) fn connect(config: AgentConfig) -> Result<ModelHandle> {
    let http = Client::builder()
        .redirect(redirect::Policy::none())
        .build()
        .context("Cannot build the agent HTTP client")?;

    let model = match (config.provider, config.api_key) {
        (Provider::OpenAi | Provider::OpenAiCompatible, Some(key)) => {
            let client = openai::CompletionsClient::builder()
                .http_client(http)
                .base_url(config.base_url)
                .api_key(key)
                .build()
                .context("Cannot build the OpenAI client")?;

            ModelHandle::new(client.completion_model(config.model))
        }
        (Provider::Anthropic, Some(key)) => {
            let client = anthropic::Client::builder()
                .http_client(http)
                .base_url(config.base_url)
                .api_key(key)
                .build()
                .context("Cannot build the Anthropic client")?;

            ModelHandle::new(client.completion_model(config.model))
        }
        (Provider::OpenAi | Provider::OpenAiCompatible, None) => {
            let client = llamafile::Client::builder()
                .http_client(http)
                .base_url(config.base_url)
                .api_key(Nothing)
                .build()
                .context("Cannot build the unauthenticated OpenAI client")?
                .with_ext(openai::OpenAICompletionsExt::default());

            ModelHandle::new(client.completion_model(config.model))
        }
        (Provider::Anthropic, None) => {
            let mut headers = HeaderMap::new();

            headers.insert(
                "anthropic-version",
                HeaderValue::from_static(anthropic::completion::ANTHROPIC_VERSION_LATEST),
            );

            let client = llamafile::Client::builder()
                .http_client(http)
                .http_headers(headers)
                .base_url(anthropic::client::normalize_anthropic_base_url(
                    &config.base_url,
                ))
                .api_key(Nothing)
                .build()
                .context("Cannot build the unauthenticated Anthropic client")?
                .with_ext(anthropic::client::AnthropicExt);

            ModelHandle::new(client.completion_model(config.model))
        }
    };

    Ok(model)
}
