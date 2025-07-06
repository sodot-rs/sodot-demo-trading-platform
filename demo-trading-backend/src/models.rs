// The models module defines the data structures used in the API requests and responses.
// It uses the `serde` library for serialization and deserialization of JSON data.
// The structures are designed to match the expected format of the API.

use axum::{
    async_trait,
    extract::{rejection::QueryRejection, FromRequestParts, Query},
    http::{request::Parts, StatusCode},
};
use binance_sdk::models::OrderResponse;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const DEFAULT_QUANTITY: f64 = 0.005;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ImportKeyRequest {
    pub(crate) api_key: String,
    pub(crate) secret_shares: [String; 3],
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ImportKeyResponse {
    pub(crate) api_key_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum Currency {
    Usd,
    Btc,
    Usdt,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct BalanceResponse {
    pub(crate) total_amount: f64,
    pub(crate) amount_currency: Currency,
    pub(crate) detailed: HashMap<Currency, f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct BuyRequest {
    pub(crate) spend_amount: f64,
    pub(crate) spend_currency: Currency,
    pub(crate) receive_currency: Currency,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct WsLoginRequest {
    pub(crate) binance_api_key: String,
    pub(crate) key_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct WsLoginResponse {
    pub(crate) status: String,
    pub(crate) connection_id: String,
    pub(crate) message: String,
}

#[derive(Debug, Serialize, Deserialize)]

pub(crate) struct GenerateKeyResponse {
    pub(crate) pubkey_pem: String,
    pub(crate) key_name: String,
    pub(crate) message: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum Symbol {
    #[default]
    BtcUsdt,
}

impl Symbol {
    pub fn as_str(&self) -> &'static str {
        match self {
            Symbol::BtcUsdt => "BTCUSDT",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradingStrategyRequest {
    #[serde(default)]
    pub symbol: Symbol,
    #[serde(default = "default_quantity")]
    pub quantity: f64,
}

fn default_quantity() -> f64 {
    DEFAULT_QUANTITY
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct TradingStrategyResponse {
    pub(crate) status: String,
    pub(crate) message: String,
    pub(crate) results: Vec<OrderResponse>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct WsRequest {
    pub(crate) connection_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
// #[serde(untagged)]
pub(crate) enum BinanceRequest {
    WebSocket(WsRequest),
    ApiKey(ApiKeyQuery),
}

impl BinanceRequest {
    pub fn client_id(&self) -> &str {
        match self {
            BinanceRequest::ApiKey(req) => &req.api_key_id,
            BinanceRequest::WebSocket(req) => &req.connection_id,
        }
    }
}

#[async_trait]
impl<S: Send + Sync> FromRequestParts<S> for BinanceRequest {
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Query(params): Query<HashMap<String, String>> = Query::from_request_parts(parts, state)
            .await
            .map_err(|e: QueryRejection| (axum::http::StatusCode::BAD_REQUEST, e.to_string()))?;
        let has_conn_id = params.contains_key("connection_id");
        let has_api_key_id = params.contains_key("api_key_id");

        match (has_conn_id, has_api_key_id) {
            (true, false) => {
                let ws_req: WsRequest = serde_qs::from_str(parts.uri.query().unwrap_or(""))
                    .map_err(|e| {
                        (
                            StatusCode::BAD_REQUEST,
                            format!("Invalid WebSocket request parameters: {}", e),
                        )
                    })?;
                Ok(BinanceRequest::WebSocket(ws_req))
            }
            (false, true) => {
                let api_key_req: ApiKeyQuery = serde_qs::from_str(parts.uri.query().unwrap_or(""))
                    .map_err(|e| {
                        (
                            StatusCode::BAD_REQUEST,
                            format!("Invalid API Key request parameters: {}", e),
                        )
                    })?;
                Ok(BinanceRequest::ApiKey(api_key_req))
            }
            (true, true) => Err((
                StatusCode::BAD_REQUEST,
                "Provide either connection_id or api_key_id, not both".to_string(),
            )),
            (false, false) => Err((
                StatusCode::BAD_REQUEST,
                "Query must include either connection_id or api_key_id".to_string(),
            )),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct WsDisconnectResponse {
    pub(crate) success: bool,
    pub(crate) message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct BuyResponse {
    pub(crate) success: bool,
    pub(crate) message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SellRequest {
    pub(crate) spend_amount: f64,
    pub(crate) spend_currency: Currency,
    pub(crate) receive_currency: Currency,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct SellResponse {
    pub(crate) success: bool,
    pub(crate) message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ConvertResponse {
    pub(crate) receive_ratio: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub(crate) enum Network {
    Ethereum,
    Bitcoin,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct DepositRequest {
    pub(crate) deposit_currency: Currency,
    pub(crate) network: Network,
    pub(crate) target_address: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct DepositResponse {
    pub(crate) tx_hash: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct DepositStatusResponse {
    pub(crate) status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct ApiKeyQuery {
    pub(crate) api_key_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ConvertQuery {
    pub(crate) spend_currency: String,
}

#[derive(Serialize)]
pub(crate) struct HealthCheckResponse {
    pub(crate) status: &'static str,
}
