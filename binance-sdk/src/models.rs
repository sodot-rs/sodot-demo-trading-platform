use serde::de::DeserializeOwned;
// This module contains the data structures used to represent the responses from the Binance API.
use serde::Deserialize;
use serde::Serialize;
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio_tungstenite::{tungstenite::Message as WsMessage, MaybeTlsStream, WebSocketStream};

/// Represents the balance of an asset in the account
#[derive(Debug, Deserialize)]
pub struct Balance {
    pub asset: String,
    pub free: String,
    pub locked: String,
}

/// Represents the account information
#[derive(Debug, Deserialize)]
pub struct AccountInfo {
    pub balances: Vec<Balance>,
    #[serde(rename = "makerCommission")]
    pub maker_commission: i32,
    #[serde(rename = "takerCommission")]
    pub taker_commission: i32,
    #[serde(rename = "buyerCommission")]
    pub buyer_commission: i32,
    #[serde(rename = "sellerCommission")]
    pub seller_commission: i32,
    #[serde(rename = "canTrade")]
    pub can_trade: bool,
    #[serde(rename = "canWithdraw")]
    pub can_withdraw: bool,
    #[serde(rename = "canDeposit")]
    pub can_deposit: bool,
    #[serde(rename = "updateTime")]
    pub update_time: u64,
    #[serde(rename = "accountType")]
    pub account_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrderResponse {
    pub symbol: String,
    #[serde(rename = "orderId")]
    pub order_id: u64,
    #[serde(rename = "orderListId")]
    pub order_list_id: i64,
    #[serde(rename = "clientOrderId")]
    pub client_order_id: String,
    #[serde(rename = "transactTime")]
    pub transact_time: u64,
    pub price: String,
    #[serde(rename = "origQty")]
    pub orig_qty: String,
    #[serde(rename = "executedQty")]
    pub executed_qty: String,
    #[serde(rename = "cummulativeQuoteQty")]
    pub cummulative_quote_qty: String,
    pub status: String,
    #[serde(rename = "timeInForce")]
    pub time_in_force: String,
    #[serde(rename = "type")]
    pub order_type: String,
    pub side: String,
    #[serde(rename = "executionTime")]
    pub execution_time: Option<u64>,
}

/// Represents the response from the average price endpoint
#[derive(Debug, Deserialize)]
pub struct SymbolAveragePrice {
    pub mins: i32,
    pub price: String,
    #[serde(rename = "closeTime")]
    pub close_time: u64,
}

#[derive(Serialize)]
pub struct BinanceRequest<T: Serialize> {
    pub id: String,
    pub method: String,
    pub params: T,
}

#[derive(Debug, Serialize, Clone)]
pub struct AuthParams {
    #[serde(rename = "apiKey")]
    pub api_key: String,
    pub timestamp: String,
    pub signature: String,
}

#[derive(Serialize)]
pub struct PlaceMarketOrderParams {
    pub symbol: String,
    pub side: String,
    #[serde(rename = "type")]
    pub order_type: String,
    pub quantity: String,
    pub timestamp: u64,
}

#[derive(Serialize)]
pub struct AccountStatusParams {
    pub timestamp: u64,
    #[serde(rename = "recvWindow")]
    pub recv_window: u64,
}

pub type SplitSink =
    futures_util::stream::SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, WsMessage>;

pub struct WebSocketConnection {
    pub writer: SplitSink,
    pub tx: mpsc::Sender<String>,
}

#[derive(Debug, Deserialize)]
pub struct BinanceWSResponse {
    pub id: String,
    #[serde(deserialize_with = "deserialize_status")]
    pub status: String,
    pub result: Option<serde_json::Value>,
    pub error: Option<ErrorInfo>,
}

impl BinanceWSResponse {
    /// Processes the WebSocket response, checking for errors and deserializing the result.
    ///
    /// This method handles the common pattern of checking the `error` field first.
    /// If no error is present, it injects the top-level `status` code into the `result`
    /// object before attempting to deserialize it into the target type `T`.
    pub fn process<T: DeserializeOwned>(self) -> Result<T, crate::error::BinanceError> {
        if let Some(error) = self.error {
            return Err(crate::error::BinanceError::ApiError(format!(
                "Code {}: {}",
                error.code, error.msg
            )));
        }

        let mut result_value = self.result.ok_or_else(|| {
            crate::error::BinanceError::WebSocketError("No result in response".into())
        })?;

        if let Some(obj) = result_value.as_object_mut() {
            obj.insert("status".to_string(), serde_json::Value::String(self.status));
        }

        serde_json::from_value(result_value).map_err(|e| {
            crate::error::BinanceError::WebSocketError(format!(
                "Failed to deserialize response to {}: {}",
                std::any::type_name::<T>(),
                e
            ))
        })
    }
}

// Some actions return status code in the status field, and others return a string value.
// In order to catch all cases, it's needed.
fn deserialize_status<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;

    let value = serde_json::Value::deserialize(deserializer)?;

    match value {
        serde_json::Value::String(s) => Ok(s),
        serde_json::Value::Number(n) => Ok(n.to_string()),
        serde_json::Value::Null => Ok("".to_string()),
        _ => Err(Error::custom("Status is neither a string nor a number")),
    }
}

#[derive(Debug, Deserialize, Clone, Serialize)]
pub struct ErrorInfo {
    pub code: i32,
    pub msg: String,
}
