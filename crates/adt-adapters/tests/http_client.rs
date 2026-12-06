use std::{
    io::ErrorKind,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use adt_adapters::http::{
    BoundedHttpClient, EndpointMode, HttpError, HttpPolicy, Method, RequestEffect,
};
use serde_json::json;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    task::JoinHandle,
};

struct Peer {
    endpoint: String,
    requests: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}

impl Drop for Peer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl Peer {
    async fn start(response: Vec<u8>) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(AtomicUsize::new(0));
        let count = requests.clone();
        let task = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let response = response.clone();
                let count = count.clone();
                tokio::spawn(async move {
                    let incoming = async {
                        let mut headers = Vec::new();
                        let mut byte = [0];
                        while headers.len() < 65_536 {
                            if stream.read(&mut byte).await.unwrap() == 0 {
                                return;
                            }
                            headers.push(byte[0]);
                            if headers.ends_with(b"\r\n\r\n") {
                                let text = String::from_utf8_lossy(&headers);
                                let length = text
                                    .lines()
                                    .find_map(|line| {
                                        let (name, value) = line.split_once(':')?;
                                        name.eq_ignore_ascii_case("content-length")
                                            .then(|| value.trim().parse::<usize>().ok())
                                            .flatten()
                                    })
                                    .unwrap_or(0);
                                if length > 65_536 {
                                    return;
                                }
                                let mut body = vec![0; length];
                                if stream.read_exact(&mut body).await.is_err() {
                                    return;
                                }
                                count.fetch_add(1, Ordering::SeqCst);
                                let _ = stream.write_all(&response).await;
                                let _ = stream.shutdown().await;
                                return;
                            }
                        }
                    };
                    let _ = tokio::time::timeout(std::time::Duration::from_secs(2), incoming).await;
                });
            }
        });
        Self {
            endpoint,
            requests,
            task,
        }
    }

    fn client(&self, max_request_bytes: usize, max_response_bytes: usize) -> BoundedHttpClient {
        BoundedHttpClient::new(
            &self.endpoint,
            Some("synthetic-test-token"),
            HttpPolicy {
                mode: EndpointMode::SyntheticLoopback,
                timeout_ms: 1_000,
                max_request_bytes,
                max_response_bytes,
            },
        )
        .unwrap()
    }
}

fn response(status: u16, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status} Synthetic\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

#[tokio::test]
async fn unexpected_write_statuses_are_uncertain_and_never_replayed() {
    for status in [201, 202, 204, 302, 401, 409, 429, 500] {
        let peer = Peer::start(response(status, "")).await;
        let error = peer
            .client(1024, 1024)
            .text(
                Method::POST,
                &["write"],
                &[],
                Some(&json!({"synthetic":true})),
                200,
                RequestEffect::Write,
            )
            .await
            .unwrap_err();
        assert_eq!(
            error,
            HttpError::UnexpectedStatus {
                status,
                uncertain: true
            }
        );
        assert_eq!(peer.requests.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn redirect_is_not_followed_and_read_failure_is_not_a_write_uncertainty() {
    let target = Peer::start(response(200, "target")).await;
    let redirect = format!(
        "HTTP/1.1 302 Found\r\nLocation: {}/target\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        target.endpoint
    );
    let peer = Peer::start(redirect.into_bytes()).await;
    let error = peer
        .client(1024, 1024)
        .text(
            Method::GET,
            &["redirect"],
            &[],
            None,
            200,
            RequestEffect::Read,
        )
        .await
        .unwrap_err();
    assert_eq!(
        error,
        HttpError::UnexpectedStatus {
            status: 302,
            uncertain: false
        }
    );
    assert_eq!(peer.requests.load(Ordering::SeqCst), 1);
    assert_eq!(target.requests.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn declared_and_chunked_response_bodies_are_bounded() {
    let oversized = "s".repeat(128);
    let declared = Peer::start(response(200, &oversized)).await;
    let error = declared
        .client(1024, 64)
        .text(
            Method::POST,
            &["write"],
            &[],
            None,
            200,
            RequestEffect::Write,
        )
        .await
        .unwrap_err();
    assert_eq!(error, HttpError::ResponseTooLarge { uncertain: true });
    let chunked = format!(
        "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n80\r\n{oversized}\r\n0\r\n\r\n"
    );
    let peer = Peer::start(chunked.into_bytes()).await;
    let error = peer
        .client(1024, 64)
        .text(Method::GET, &["read"], &[], None, 200, RequestEffect::Read)
        .await
        .unwrap_err();
    assert_eq!(error, HttpError::ResponseTooLarge { uncertain: false });
    assert_eq!(peer.requests.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn oversized_request_is_rejected_before_socket_dispatch() {
    let peer = Peer::start(response(200, "{}")).await;
    let error = peer
        .client(32, 1024)
        .text(
            Method::POST,
            &["write"],
            &[],
            Some(&json!({"content":"s".repeat(128)})),
            200,
            RequestEffect::Write,
        )
        .await
        .unwrap_err();
    assert_eq!(error, HttpError::InvalidRequest);
    assert_eq!(peer.requests.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn peer_error_and_malformed_success_bodies_do_not_escape_in_errors() {
    let private_marker = "synthetic-private-peer-body";
    for status in [200, 403, 503] {
        let peer = Peer::start(response(status, private_marker)).await;
        let error = peer
            .client(1024, 1024)
            .json::<serde_json::Value>(
                Method::POST,
                &["write"],
                &[],
                None,
                200,
                RequestEffect::Write,
            )
            .await
            .unwrap_err();
        assert!(error.uncertain());
        assert!(!format!("{error:?} {error}").contains(private_marker));
        assert!(!format!("{error:?} {error}").contains("synthetic-test-token"));
        assert!(!format!("{error:?} {error}").contains(&peer.endpoint));
        assert_eq!(peer.requests.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn ambient_proxy_settings_are_ignored_in_an_isolated_test_process() {
    let proxy = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    proxy.set_nonblocking(true).unwrap();
    let endpoint = format!("http://{}", proxy.local_addr().unwrap());
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", "ambient_proxy_child", "--nocapture"])
        .env("ADT_TEST_SYNTHETIC_PROXY_CHILD", "1");
    for key in [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "ALL_PROXY",
        "http_proxy",
        "https_proxy",
        "all_proxy",
    ] {
        child.env(key, &endpoint);
    }
    child.env("NO_PROXY", "").env("no_proxy", "");
    let output = child.output().unwrap();
    assert!(
        output.status.success(),
        "isolated proxy test failed: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(proxy.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

#[tokio::test]
async fn ambient_proxy_child() {
    if std::env::var("ADT_TEST_SYNTHETIC_PROXY_CHILD").as_deref() != Ok("1") {
        return;
    }
    let peer = Peer::start(response(200, "direct synthetic response")).await;
    let text = peer
        .client(1024, 1024)
        .text(
            Method::GET,
            &["direct"],
            &[],
            None,
            200,
            RequestEffect::Read,
        )
        .await
        .unwrap();
    assert_eq!(text, "direct synthetic response");
    assert_eq!(peer.requests.load(Ordering::SeqCst), 1);
}
