use crate::error::CoreError;
use super::chat::ChatMessage;
use super::models::{ModelInfo, ModelsResponse};
use super::options::AIRequestOptions;
use futures_util::{Stream, StreamExt};
use reqwest::header::CONTENT_TYPE;
use std::pin::Pin;

/// AI 请求超时(秒),默认 600s 以兼容响应较慢的自托管网关/大文档生成;
/// 可通过环境变量 AI_TIMEOUT_SECS 覆盖。请求级 options.timeout_seconds 优先。
fn ai_timeout_secs() -> u64 {
    std::env::var("AI_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600)
}

pub struct AIClient {
    client: Result<reqwest::Client, reqwest::Error>,
    endpoint: String,
    api_key: String,
    options: Option<AIRequestOptions>,
}

impl AIClient {
    pub fn new(endpoint: &str, api_key: &str) -> Self {
        let trimmed = endpoint.trim().trim_end_matches('/');
        let stripped = trimmed
            .to_lowercase()
            .ends_with("/chat/completions")
            .then(|| &trimmed[..trimmed.len() - "/chat/completions".len()])
            .unwrap_or(trimmed);
        let endpoint = stripped.trim_end_matches('/');
        let endpoint = match reqwest::Url::parse(endpoint) {
            Ok(mut url) if url.host_str() == Some("localhost") => {
                url.set_host(Some("127.0.0.1")).expect("valid IPv4 host");
                url.as_str().trim_end_matches('/').to_owned()
            }
            _ => endpoint.to_owned(),
        };
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build();
        Self {
            client,
            endpoint,
            api_key: api_key.to_string(),
            options: None,
        }
    }

    pub fn is_local(&self) -> bool {
        let Ok(url) = reqwest::Url::parse(&self.endpoint) else { return false; };
        let loopback = match url.host() {
            Some(_) => url.host_str().is_some_and(|host| {
                host.trim_matches(['[', ']']).parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
            }),
            _ => false,
        };
        loopback && matches!(url.scheme(), "http" | "https")
            && url.username().is_empty() && url.password().is_none()
            && url.query().is_none() && url.fragment().is_none()
    }

    fn local_client(&self) -> Result<&reqwest::Client, CoreError> {
        if !self.is_local() {
            return Err(CoreError::AI("Only local AI endpoints on loopback are allowed".into()));
        }
        self.client.as_ref().map_err(|e| CoreError::AI(e.to_string()))
    }

    fn authenticate(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if self.api_key.is_empty() {
            request
        } else {
            request.bearer_auth(&self.api_key)
        }
    }

    pub fn with_options(mut self, options: Option<AIRequestOptions>) -> Result<Self, CoreError> {
        if let Some(ref options) = options {
            options.validate()?;
        }
        self.options = options;
        Ok(self)
    }

    pub async fn fetch_models(&self) -> Result<Vec<ModelInfo>, CoreError> {
        let url = format!("{}/models", self.endpoint);
        let response = self.authenticate(self.local_client()?.get(&url))
            .timeout(std::time::Duration::from_secs(15))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(CoreError::AI(format!("HTTP {status}: {body}")));
        }

        let models_response: ModelsResponse = response.json().await?;
        Ok(models_response.data)
    }

    pub async fn chat(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        model: &str,
    ) -> Result<String, CoreError> {
        let body = serde_json::json!({
            "model": model,
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt}
            ],
            "temperature": 0.7,
            "max_tokens": 16384,
        });
        self.post_chat(body).await
    }

    pub async fn chat_with_max_tokens(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        model: &str,
        max_tokens: Option<u32>,
    ) -> Result<String, CoreError> {
        let mut body = serde_json::json!({
            "model": model,
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt}
            ],
            "temperature": 0.7,
        });
        if let Some(mt) = max_tokens {
            body["max_tokens"] = serde_json::json!(mt);
        }
        self.post_chat(body).await
    }

    /// Streaming chat completion. Returns a stream of *text deltas* already
    /// parsed out of the OpenAI-compatible SSE body. Errors before the first
    /// byte surface as `Err`; in-stream failures surface as a stream item.
    pub async fn chat_messages_stream(
        &self,
        messages: Vec<ChatMessage>,
        model: &str,
    ) -> Result<Pin<Box<dyn Stream<Item = Result<String, CoreError>> + Send>>, CoreError> {
        let mut body = serde_json::json!({
            "model": model,
            "messages": messages,
            "temperature": 0.7,
            "max_tokens": 16384,
            "stream": true,
        });
        if let Some(options) = self.options.as_ref() {
            options.apply(&mut body);
        }
        let timeout = self
            .options
            .as_ref()
            .and_then(|o| o.timeout_seconds)
            .unwrap_or_else(ai_timeout_secs);

        let url = format!("{}/chat/completions", self.endpoint);
        let response = self.authenticate(self.local_client()?.post(&url))
            .header(CONTENT_TYPE, "application/json")
            .json(&body)
            .timeout(std::time::Duration::from_secs(timeout))
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(CoreError::AI(format!("HTTP {status}: {text}")));
        }

        let mut byte_stream = response.bytes_stream();
        let stream = async_stream::try_stream! {
            let mut buffer = Vec::new();
            while let Some(chunk) = byte_stream.next().await {
                buffer.extend_from_slice(&chunk?);
                while let Some(pos) = buffer.iter().position(|byte| *byte == b'\n') {
                    let line = String::from_utf8_lossy(&buffer[..pos]);
                    let Some(data) = line.strip_prefix("data:") else {
                        buffer.drain(..=pos);
                        continue;
                    };
                    let data = data.trim();
                    if data == "[DONE]" {
                        return;
                    }
                    let delta = serde_json::from_str::<serde_json::Value>(data)
                        .ok()
                        .and_then(|value| value["choices"][0]["delta"]["content"].as_str().map(str::to_owned));
                    buffer.drain(..=pos);
                    if let Some(text) = delta.filter(|text| !text.is_empty()) {
                        yield text;
                    }
                }
            }
        };

        Ok(Box::pin(stream))
    }

    async fn post_chat(&self, body: serde_json::Value) -> Result<String, CoreError> {
        let mut body = body;
        if let Some(options) = self.options.as_ref() {
            options.apply(&mut body);
        }
        let retries = self.options.as_ref().map(|o| o.retries).unwrap_or(0);
        let timeout = self
            .options
            .as_ref()
            .and_then(|o| o.timeout_seconds)
            .unwrap_or_else(ai_timeout_secs);

        let mut last_error: Option<CoreError> = None;
        for attempt in 0..=retries {
            match self.post_chat_once(&body, timeout).await {
                Ok(content) => return Ok(content),
                Err((error, retryable)) => {
                    if !retryable || attempt == retries {
                        return Err(error);
                    }
                    last_error = Some(error);
                    tokio::time::sleep(std::time::Duration::from_secs(u64::from(attempt + 1))).await;
                }
            }
        }
        Err(last_error.unwrap_or_else(|| CoreError::AI("request failed".to_string())))
    }

    async fn post_chat_once(
        &self,
        body: &serde_json::Value,
        timeout_secs: u64,
    ) -> Result<String, (CoreError, bool)> {
        fn transport_error(error: reqwest::Error) -> (CoreError, bool) {
            let retryable = error.is_timeout() || error.is_connect() || error.is_body();
            (error.into(), retryable)
        }

        let url = format!("{}/chat/completions", self.endpoint);
        let client = self.local_client().map_err(|error| (error, false))?;
        let response = self.authenticate(client.post(&url))
            .header(CONTENT_TYPE, "application/json")
            .json(body)
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .send()
            .await
            .map_err(transport_error)?;

        let status = response.status();
        let text = response.text().await.map_err(transport_error)?;

        if !status.is_success() {
            let retryable = status.as_u16() == 408
                || status.as_u16() == 429
                || status.is_server_error();
            return Err((CoreError::AI(format!("HTTP {status}: {text}")), retryable));
        }

        let json: serde_json::Value =
            serde_json::from_str(&text).map_err(|e| (e.into(), false))?;
        let content = json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();

        if content.trim().is_empty() {
            return Err((CoreError::AI("empty response from AI".to_string()), false));
        }
        Ok(content)
    }
}
