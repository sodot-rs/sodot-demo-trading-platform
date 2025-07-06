use thiserror::Error;

#[derive(Debug, Error)]
pub enum BinanceError {
    #[error("Binance REST API error: {0}")]
    ApiError(String),
    #[error("Communication error: {0}")]
    RequestError(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),
    #[error("Unknown error: {0}")]
    Unknown(String),
    #[error("WebSocket error: {0}")]
    WebSocketError(String),
}

impl From<anyhow::Error> for BinanceError {
    fn from(err: anyhow::Error) -> Self {
        BinanceError::Unknown(err.to_string())
    }
}
