// The models module defines the data structures used in the API requests and responses.
// It uses the `serde` library for serialization and deserialization of JSON data.
// The structures are designed to match the expected format of the API.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

#[derive(Debug, Deserialize)]
pub(crate) struct ApiKeyQuery {
    pub(crate) api_key_id: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ConvertQuery {
    pub(crate) spend_currency: String,
}
