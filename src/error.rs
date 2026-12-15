use thiserror::Error;

#[derive(Error, Debug)]
pub enum WsClientError {
    #[error("TLS error: {0}")]
    Tls(#[from] native_tls::Error),
    #[error("WebSocket error: {0}")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),
    #[error("JSON serialize error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Proxy error: {0}")]
    Proxy(#[from] tokio_socks::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Handshake error")]
    Handshake,
    #[error("Unknown response")]
    UnknownResponse,
    #[error("Connection closed{}", .0.as_ref().map(|reason| format!(": {reason}")).unwrap_or_default())]
    ConnectionClosed(Option<String>),
    #[error("Timeout while waiting for response")]
    Timeout,
}
