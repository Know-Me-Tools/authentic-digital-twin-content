//! Bounded host-owned HTTP transport. Construction never resolves credentials or connects.

use std::time::Duration;

use reqwest::{
    Client, RequestBuilder,
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use url::Url;

use crate::config::numeric_loopback;

pub use reqwest::Method;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EndpointMode {
    HttpsOnly,
    /// HTTPS to any host, or plain HTTP to a numeric loopback address.
    LocalLoopback,
    SyntheticLoopback,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HttpPolicy {
    pub mode: EndpointMode,
    pub timeout_ms: u64,
    pub max_request_bytes: usize,
    pub max_response_bytes: usize,
}

impl Default for HttpPolicy {
    fn default() -> Self {
        Self {
            mode: EndpointMode::HttpsOnly,
            timeout_ms: 30_000,
            max_request_bytes: 8 * 1024 * 1024,
            max_response_bytes: 4 * 1024 * 1024,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestEffect {
    Read,
    Write,
}

/// Errors contain neither peer bodies, source text, URLs nor credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HttpError {
    InvalidConfiguration,
    InvalidRequest,
    Transport { uncertain: bool },
    UnexpectedStatus { status: u16, uncertain: bool },
    ResponseTooLarge { uncertain: bool },
    InvalidResponse { uncertain: bool },
    IdentityMismatch,
    VersionMismatch,
    UnsupportedStatus,
}

impl HttpError {
    pub fn uncertain(&self) -> bool {
        match self {
            Self::Transport { uncertain }
            | Self::UnexpectedStatus { uncertain, .. }
            | Self::ResponseTooLarge { uncertain }
            | Self::InvalidResponse { uncertain } => *uncertain,
            _ => false,
        }
    }
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfiguration => f.write_str("invalid outbound configuration"),
            Self::InvalidRequest => f.write_str("invalid bounded outbound request"),
            Self::Transport { .. } => f.write_str("outbound transport did not confirm a response"),
            Self::UnexpectedStatus { status, .. } => write!(f, "upstream returned HTTP {status}"),
            Self::ResponseTooLarge { .. } => f.write_str("upstream response exceeded its bound"),
            Self::InvalidResponse { .. } => {
                f.write_str("upstream response did not match its contract")
            }
            Self::IdentityMismatch => f.write_str("upstream identity did not match the binding"),
            Self::VersionMismatch => {
                f.write_str("upstream version did not match the required version")
            }
            Self::UnsupportedStatus => f.write_str("upstream reported an unsupported state"),
        }
    }
}
impl std::error::Error for HttpError {}

/// Deliberately has no Debug implementation: the authorization header is secret.
#[derive(Clone)]
pub struct BoundedHttpClient {
    client: Client,
    endpoint: Url,
    authorization: Option<HeaderValue>,
    policy: HttpPolicy,
}

impl BoundedHttpClient {
    pub fn new(
        endpoint: &str,
        bearer: Option<&str>,
        policy: HttpPolicy,
    ) -> Result<Self, HttpError> {
        if policy.timeout_ms == 0
            || policy.timeout_ms > 120_000
            || policy.max_request_bytes == 0
            || policy.max_request_bytes > 16 * 1024 * 1024
            || policy.max_response_bytes == 0
            || policy.max_response_bytes > 16 * 1024 * 1024
        {
            return Err(HttpError::InvalidConfiguration);
        }
        let endpoint = Url::parse(endpoint).map_err(|_| HttpError::InvalidConfiguration)?;
        if !endpoint.username().is_empty()
            || endpoint.password().is_some()
            || endpoint.query().is_some()
            || endpoint.fragment().is_some()
            || endpoint.cannot_be_a_base()
            || endpoint.host_str().is_none()
        {
            return Err(HttpError::InvalidConfiguration);
        }
        let numeric_loopback = numeric_loopback(&endpoint);
        let allowed = match (policy.mode, endpoint.scheme()) {
            (EndpointMode::HttpsOnly | EndpointMode::LocalLoopback, "https") => true,
            (EndpointMode::LocalLoopback, "http") => numeric_loopback,
            (EndpointMode::SyntheticLoopback, "http" | "https") => numeric_loopback,
            _ => false,
        };
        if !allowed {
            return Err(HttpError::InvalidConfiguration);
        }
        let authorization = bearer
            .map(|token| {
                if token.is_empty() || token.len() > 16_384 {
                    return Err(HttpError::InvalidConfiguration);
                }
                let mut value = HeaderValue::from_str(&format!("Bearer {token}"))
                    .map_err(|_| HttpError::InvalidConfiguration)?;
                value.set_sensitive(true);
                Ok(value)
            })
            .transpose()?;
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(Duration::from_millis(policy.timeout_ms))
            .connect_timeout(Duration::from_millis(policy.timeout_ms))
            .build()
            .map_err(|_| HttpError::InvalidConfiguration)?;
        Ok(Self {
            client,
            endpoint,
            authorization,
            policy,
        })
    }

    fn request(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        query: &[(&str, &str)],
    ) -> Result<RequestBuilder, HttpError> {
        if segments.is_empty() || segments.len() > 32 || headers.len() > 8 || query.len() > 8 {
            return Err(HttpError::InvalidRequest);
        }
        let mut url = self.endpoint.clone();
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| HttpError::InvalidRequest)?;
            path.pop_if_empty();
            for (index, segment) in segments.iter().enumerate() {
                if segment.len() > 512
                    || matches!(*segment, "." | "..")
                    || segment.chars().any(char::is_control)
                    || (segment.is_empty() && index + 1 != segments.len())
                {
                    return Err(HttpError::InvalidRequest);
                }
                path.push(segment);
            }
        }
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query {
                if key.is_empty()
                    || key.len() > 128
                    || value.len() > 8192
                    || key.chars().chain(value.chars()).any(char::is_control)
                {
                    return Err(HttpError::InvalidRequest);
                }
                pairs.append_pair(key, value);
            }
        }
        let mut values = HeaderMap::new();
        if let Some(auth) = &self.authorization {
            values.insert(AUTHORIZATION, auth.clone());
        }
        for (name, value) in headers {
            let name =
                HeaderName::from_bytes(name.as_bytes()).map_err(|_| HttpError::InvalidRequest)?;
            if !name.as_str().starts_with("x-") || value.len() > 1024 || values.contains_key(&name)
            {
                return Err(HttpError::InvalidRequest);
            }
            values.insert(
                name,
                HeaderValue::from_str(value).map_err(|_| HttpError::InvalidRequest)?,
            );
        }
        Ok(self.client.request(method, url).headers(values))
    }

    async fn read(
        &self,
        request: RequestBuilder,
        expected_status: u16,
        effect: RequestEffect,
    ) -> Result<Vec<u8>, HttpError> {
        let uncertain = effect == RequestEffect::Write;
        let mut response = request
            .send()
            .await
            .map_err(|_| HttpError::Transport { uncertain })?;
        let status = response.status().as_u16();
        if status != expected_status {
            // A dispatched write may have taken effect even when its response violates
            // the contract. This shared transport has no endpoint-specific no-effect
            // guarantee, including for unexpected 2xx or nominal rejection statuses.
            return Err(HttpError::UnexpectedStatus { status, uncertain });
        }
        if response
            .content_length()
            .is_some_and(|size| size > self.policy.max_response_bytes as u64)
        {
            return Err(HttpError::ResponseTooLarge { uncertain });
        }
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| HttpError::Transport { uncertain })?
        {
            if chunk.len() > self.policy.max_response_bytes.saturating_sub(body.len()) {
                return Err(HttpError::ResponseTooLarge { uncertain });
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }

    #[allow(clippy::too_many_arguments)]
    async fn bytes(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        expected_status: u16,
        effect: RequestEffect,
        query: &[(&str, &str)],
    ) -> Result<Vec<u8>, HttpError> {
        let mut request = self.request(method, segments, headers, query)?;
        if let Some(body) = body {
            if body.len() > self.policy.max_request_bytes {
                return Err(HttpError::InvalidRequest);
            }
            request = request
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body.to_vec());
        }
        self.read(request, expected_status, effect).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn json_bytes<T: DeserializeOwned>(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        expected_status: u16,
        effect: RequestEffect,
    ) -> Result<T, HttpError> {
        let bytes = self
            .bytes(
                method,
                segments,
                headers,
                body,
                expected_status,
                effect,
                &[],
            )
            .await?;
        serde_json::from_slice(&bytes).map_err(|_| HttpError::InvalidResponse {
            uncertain: effect == RequestEffect::Write,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn json<T: DeserializeOwned>(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        body: Option<&Value>,
        expected_status: u16,
        effect: RequestEffect,
    ) -> Result<T, HttpError> {
        self.json_query(
            method,
            segments,
            headers,
            body,
            expected_status,
            effect,
            &[],
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn json_query<T: DeserializeOwned>(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        body: Option<&Value>,
        expected_status: u16,
        effect: RequestEffect,
        query: &[(&str, &str)],
    ) -> Result<T, HttpError> {
        let body = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|_| HttpError::InvalidRequest)?;
        let bytes = self
            .bytes(
                method,
                segments,
                headers,
                body.as_deref(),
                expected_status,
                effect,
                query,
            )
            .await?;
        serde_json::from_slice(&bytes).map_err(|_| HttpError::InvalidResponse {
            uncertain: effect == RequestEffect::Write,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn text(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        body: Option<&Value>,
        expected_status: u16,
        effect: RequestEffect,
    ) -> Result<String, HttpError> {
        let body = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|_| HttpError::InvalidRequest)?;
        let bytes = self
            .bytes(
                method,
                segments,
                headers,
                body.as_deref(),
                expected_status,
                effect,
                &[],
            )
            .await?;
        String::from_utf8(bytes).map_err(|_| HttpError::InvalidResponse {
            uncertain: effect == RequestEffect::Write,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn empty(
        &self,
        method: Method,
        segments: &[&str],
        headers: &[(&str, &str)],
        body: Option<&Value>,
        expected_status: u16,
        effect: RequestEffect,
    ) -> Result<(), HttpError> {
        let body = body
            .map(serde_json::to_vec)
            .transpose()
            .map_err(|_| HttpError::InvalidRequest)?;
        let bytes = self
            .bytes(
                method,
                segments,
                headers,
                body.as_deref(),
                expected_status,
                effect,
                &[],
            )
            .await?;
        if !bytes.is_empty() {
            return Err(HttpError::InvalidResponse {
                uncertain: effect == RequestEffect::Write,
            });
        }
        Ok(())
    }

    /// POST one JSON-RPC message to the configured endpoint itself. MCP servers
    /// require both media types in Accept; an event-stream reply is refused.
    pub async fn json_rpc<T: DeserializeOwned>(
        &self,
        body: &Value,
        effect: RequestEffect,
    ) -> Result<T, HttpError> {
        let body = serde_json::to_vec(body).map_err(|_| HttpError::InvalidRequest)?;
        if body.len() > self.policy.max_request_bytes {
            return Err(HttpError::InvalidRequest);
        }
        let mut headers = HeaderMap::new();
        if let Some(auth) = &self.authorization {
            headers.insert(AUTHORIZATION, auth.clone());
        }
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/json, text/event-stream"),
        );
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        let request = self
            .client
            .post(self.endpoint.clone())
            .headers(headers)
            .body(body);
        let bytes = self.read(request, 200, effect).await?;
        serde_json::from_slice(&bytes).map_err(|_| HttpError::InvalidResponse {
            uncertain: effect == RequestEffect::Write,
        })
    }

    pub async fn multipart_file<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        headers: &[(&str, &str)],
        filename: &str,
        bytes: &[u8],
    ) -> Result<T, HttpError> {
        if filename.is_empty()
            || filename.len() > 255
            || filename.chars().any(char::is_control)
            || bytes.len().saturating_add(1024) > self.policy.max_request_bytes
        {
            return Err(HttpError::InvalidRequest);
        }
        let part = reqwest::multipart::Part::bytes(bytes.to_vec())
            .file_name(filename.to_owned())
            .mime_str("text/plain; charset=utf-8")
            .map_err(|_| HttpError::InvalidRequest)?;
        let request = self
            .request(Method::POST, segments, headers, &[])?
            .multipart(reqwest::multipart::Form::new().part("file", part));
        let bytes = self.read(request, 202, RequestEffect::Write).await?;
        serde_json::from_slice(&bytes).map_err(|_| HttpError::InvalidResponse { uncertain: true })
    }
}
