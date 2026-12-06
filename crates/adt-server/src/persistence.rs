//! Durable MCP metadata only. A store is bound to one verified principal/scope.
use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use futures::stream;
use rmcp::transport::{
    common::server_side_http::ServerSseMessage,
    streamable_http_server::session::store::{
        EventId, EventStore, EventStoreError, EventStream, SessionState, SessionStore,
        SessionStoreError,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::{io::AsyncWriteExt, sync::Mutex};
use uuid::Uuid;

use crate::config::sha256;

#[derive(Clone)]
pub(crate) struct MetadataStore {
    root: PathBuf,
    gate: Arc<Mutex<()>>,
}

#[derive(Serialize, Deserialize)]
struct StoredEvent {
    id: String,
    stream_id: String,
    message: Option<Value>,
    retry_ms: Option<u64>,
}

impl MetadataStore {
    pub(crate) async fn open(root: PathBuf) -> io::Result<Self> {
        tokio::fs::create_dir_all(root.join("sessions")).await?;
        tokio::fs::create_dir_all(root.join("events")).await?;
        Ok(Self {
            root,
            gate: Arc::new(Mutex::new(())),
        })
    }

    fn session_path(&self, id: &str) -> PathBuf {
        self.root
            .join("sessions")
            .join(format!("{}.json", sha256(id.as_bytes())))
    }

    pub(crate) async fn owns_session(&self, id: &str) -> bool {
        tokio::fs::try_exists(self.session_path(id))
            .await
            .unwrap_or(false)
    }

    fn event_path(&self, id: &str) -> Option<PathBuf> {
        let parts: Vec<_> = id.split('.').collect();
        if parts.len() != 3
            || parts[0].len() != 64
            || !parts[0].bytes().all(|c| c.is_ascii_hexdigit())
            || parts[1].len() != 20
            || !parts[1].bytes().all(|c| c.is_ascii_digit())
            || Uuid::parse_str(parts[2]).is_err()
        {
            return None;
        }
        Some(
            self.root
                .join("events")
                .join(parts[0])
                .join(format!("{}.json", parts[1])),
        )
    }

    async fn read_event(&self, id: &str) -> io::Result<StoredEvent> {
        let path = self
            .event_path(id)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        let record: StoredEvent = serde_json::from_slice(&tokio::fs::read(path).await?)?;
        if record.id != id {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(record)
    }

    pub(crate) async fn owns_event(&self, id: &str) -> bool {
        self.read_event(id).await.is_ok()
    }
}

async fn durable_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension(format!("{}.pending", Uuid::new_v4()));
    let mut file = tokio::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)
        .await?;
    file.write_all(bytes).await?;
    file.sync_all().await?;
    drop(file);
    tokio::fs::rename(&temporary, path).await?;
    // Persist the directory entry on Unix; Windows file flush is performed above.
    #[cfg(unix)]
    {
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?
            .to_owned();
        tokio::task::spawn_blocking(move || std::fs::File::open(parent)?.sync_all())
            .await
            .map_err(io::Error::other)??;
    }
    Ok(())
}

#[async_trait::async_trait]
impl SessionStore for MetadataStore {
    async fn load(&self, session_id: &str) -> Result<Option<SessionState>, SessionStoreError> {
        let _guard = self.gate.lock().await;
        match tokio::fs::read(self.session_path(session_id)).await {
            Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    async fn store(&self, session_id: &str, state: &SessionState) -> Result<(), SessionStoreError> {
        let _guard = self.gate.lock().await;
        let path = self.session_path(session_id);
        // Initialized parameters are immutable; reconnect never replaces them.
        if tokio::fs::try_exists(&path).await? {
            return Ok(());
        }
        durable_new(&path, &serde_json::to_vec(state)?).await?;
        Ok(())
    }

    async fn delete(&self, session_id: &str) -> Result<(), SessionStoreError> {
        let _guard = self.gate.lock().await;
        match tokio::fs::remove_file(self.session_path(session_id)).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

#[async_trait::async_trait]
impl EventStore for MetadataStore {
    async fn store_event(
        &self,
        stream_id: &str,
        event: &ServerSseMessage,
    ) -> Result<EventId, EventStoreError> {
        let _guard = self.gate.lock().await;
        let stream_key = sha256(stream_id.as_bytes());
        let directory = self.root.join("events").join(&stream_key);
        tokio::fs::create_dir_all(&directory).await?;
        let mut entries = tokio::fs::read_dir(&directory).await?;
        let mut sequence = 0u64;
        while let Some(entry) = entries.next_entry().await? {
            if entry.path().extension().is_some_and(|e| e == "json")
                && let Some(number) = entry
                    .path()
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .and_then(|s| s.parse::<u64>().ok())
            {
                sequence = sequence.max(number);
            }
        }
        sequence = sequence
            .checked_add(1)
            .ok_or_else(|| io::Error::other("event sequence exhausted"))?;
        let id = format!("{stream_key}.{sequence:020}.{}", Uuid::new_v4());
        let record = StoredEvent {
            id: id.clone(),
            stream_id: stream_id.to_owned(),
            message: event
                .message
                .as_ref()
                .map(|message| serde_json::to_value(message.as_ref()))
                .transpose()?,
            retry_ms: event
                .retry
                .map(|retry| retry.as_millis().min(u64::MAX as u128) as u64),
        };
        durable_new(
            &directory.join(format!("{sequence:020}.json")),
            &serde_json::to_vec(&record)?,
        )
        .await?;
        Ok(id)
    }

    async fn replay_events_after(
        &self,
        last_event_id: &str,
    ) -> Result<EventStream, EventStoreError> {
        let _guard = self.gate.lock().await;
        let cursor = self.read_event(last_event_id).await?;
        let cursor_path = self
            .event_path(last_event_id)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        let directory = cursor_path
            .parent()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        let mut entries = tokio::fs::read_dir(directory).await?;
        let mut paths = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            if entry.path().extension().is_some_and(|e| e == "json") && entry.path() > cursor_path {
                paths.push(entry.path());
            }
        }
        paths.sort();
        let mut events = Vec::new();
        for path in paths {
            let record: StoredEvent = serde_json::from_slice(&tokio::fs::read(path).await?)?;
            if record.stream_id != cursor.stream_id {
                return Err(io::Error::other("stream mismatch").into());
            }
            let mut event = ServerSseMessage::default();
            event.event_id = Some(record.id);
            event.message = record
                .message
                .map(serde_json::from_value)
                .transpose()?
                .map(Arc::new);
            event.retry = record.retry_ms.map(Duration::from_millis);
            events.push(event);
        }
        Ok(Box::pin(stream::iter(events)))
    }
}
