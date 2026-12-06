use std::{io, path::PathBuf};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().as_deref() != Some(std::ffi::OsStr::new("--config")) {
        return Err(io::Error::other("usage: adt-server --config <configuration.json>").into());
    }
    let path = arguments
        .next()
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("configuration path is required"))?;
    if arguments.next().is_some() {
        return Err(io::Error::other("unexpected argument").into());
    }
    let config: adt_server::ServerConfig = serde_json::from_slice(&tokio::fs::read(path).await?)
        .map_err(|_| io::Error::other("configuration is invalid"))?;
    let bind = config.bind;
    let app = adt_server::application(config).await?;
    let listener = tokio::net::TcpListener::bind(bind).await?;
    eprintln!("ADT listening on {}", listener.local_addr()?);
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
