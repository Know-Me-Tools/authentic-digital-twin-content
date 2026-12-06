//! One bounded, stateless text completion. No tools, retrieval or agent session execution.
use crate::{BoundedHttpClient, HttpError, HttpPolicy, RequestEffect};
use serde_json::Value;

/// Contains an ephemeral peer body, so deliberately does not implement Debug.
pub struct CompositionResponse {
    pub model: String,
    pub content: String,
    pub body: String,
}

pub struct CompositionClient {
    http: BoundedHttpClient,
}

impl CompositionClient {
    pub fn new(
        endpoint: &str,
        bearer: Option<&str>,
        policy: HttpPolicy,
    ) -> Result<Self, HttpError> {
        Ok(Self {
            http: BoundedHttpClient::new(endpoint, bearer, policy)?,
        })
    }

    /// The host owns the allowlisted request and authorizes its exact bytes before this call.
    pub async fn complete(&self, request: &Value) -> Result<CompositionResponse, HttpError> {
        let body = self
            .http
            .text(
                crate::http::Method::POST,
                &["chat", "completions"],
                &[],
                Some(request),
                200,
                RequestEffect::Write,
            )
            .await?;
        let invalid = || HttpError::InvalidResponse { uncertain: true };
        let response: Value = serde_json::from_str(&body).map_err(|_| invalid())?;
        let choices = response["choices"].as_array().ok_or_else(invalid)?;
        if choices.len() != 1 || choices[0]["finish_reason"] != "stop" {
            return Err(invalid());
        }
        let message = &choices[0]["message"];
        if message["role"] != "assistant"
            || message
                .get("tool_calls")
                .is_some_and(|v| !v.is_null() && v.as_array().is_none_or(|a| !a.is_empty()))
            || message.get("function_call").is_some_and(|v| !v.is_null())
            || message.get("refusal").is_some_and(|v| !v.is_null())
        {
            return Err(invalid());
        }
        let model = response["model"].as_str().ok_or_else(invalid)?;
        if model.trim().is_empty() || model.len() > 256 || model.chars().any(char::is_control) {
            return Err(invalid());
        }
        let content = message["content"].as_str().ok_or_else(invalid)?;
        if content.trim().is_empty() {
            return Err(invalid());
        }
        Ok(CompositionResponse {
            model: model.to_owned(),
            content: content.to_owned(),
            body,
        })
    }
}
