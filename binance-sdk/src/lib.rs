use models::{AccountInfo, OrderResponse, SymbolAveragePrice};
use reqwest::{
    header::{HeaderMap, HeaderValue},
    Client, Method,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{collections::HashMap, future::Future};
use thiserror::Error;
use tracing::{debug, warn};

pub mod models;

const TESTNET_URL: &str = "https://testnet.binance.vision";

pub trait BinanceRequestSigner {
    /// Sign the payload and return the signature bytes
    fn sign(&self, payload: &str) -> impl Future<Output = Result<Vec<u8>, anyhow::Error>> + Send;
}

/// Default HMAC-SHA256 implementation of the Signer trait
/// This one is not secure as it requires the secret key to be available fully on the trading machine.
#[derive(Clone)]
pub struct HmacSha256Signer<'a> {
    secret_key: &'a [u8],
}

impl<'a> HmacSha256Signer<'a> {
    pub fn new(secret_key: &'a [u8]) -> Self {
        HmacSha256Signer { secret_key }
    }
}

impl BinanceRequestSigner for HmacSha256Signer<'_> {
    async fn sign(&self, message: &str) -> Result<Vec<u8>, anyhow::Error> {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;

        type HmacSha256 = Hmac<Sha256>;

        let mut mac =
            HmacSha256::new_from_slice(self.secret_key).expect("HMAC can take key of any size");
        mac.update(message.as_bytes());

        Ok(mac.finalize().into_bytes().to_vec())
    }
}

#[derive(Debug, Error)]
pub enum BinanceClientError {
    #[error("Binance API error: {0}")]
    ApiError(String),
    #[error("Communication error: {0}")]
    RequestError(#[from] reqwest::Error),
    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),
    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl From<anyhow::Error> for BinanceClientError {
    fn from(err: anyhow::Error) -> Self {
        BinanceClientError::Unknown(err.to_string())
    }
}

#[derive(Clone)]
pub struct BinanceClient<S: BinanceRequestSigner + Clone> {
    signer: S,
    rest_client: Client,
    base_url: String,
}

impl<S: BinanceRequestSigner + Clone> BinanceClient<S> {
    /// Create a new BinanceClient instance
    /// If `base_url` is None, it defaults to the testnet URL.
    pub fn new(
        api_key: &str,
        signer: S,
        base_url: Option<String>,
    ) -> Result<Self, BinanceClientError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "X-MBX-APIKEY",
            HeaderValue::from_str(api_key).expect("API key must be valid UTF-8"),
        );

        let client = Client::builder().default_headers(headers).build()?;

        Ok(BinanceClient {
            signer,
            rest_client: client,
            base_url: base_url.unwrap_or_else(|| TESTNET_URL.to_string()),
        })
    }

    fn get_timestamp(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_millis()
            .try_into()
            .expect("Timestamp overflow")
    }

    async fn sign_query(&self, params: &str) -> Result<String, BinanceClientError> {
        Ok(hex::encode(self.signer.sign(params).await?))
    }

    async fn send_unauth_api<T: DeserializeOwned>(
        base_url: String,
        method: Method,
        endpoint: &str,
        query_params: HashMap<&'static str, String>,
    ) -> Result<T, BinanceClientError> {
        let query_str = query_params
            .iter()
            .fold(String::new(), |acc, (key, value)| {
                format!("{}&{}={}", acc, key, value)
            });

        let url = format!("{}{}?{}", base_url, endpoint, query_str);
        debug!("Request URL: {}", url);
        let client = Client::new();
        let response = client.request(method, &url).send().await?;
        debug!("Response status: {}", response.status());

        if !response.status().is_success() {
            let error_text = response.text().await?;
            warn!("Error response: {}", error_text);
            return Err(BinanceClientError::ApiError(error_text));
        }

        let response_text = response.bytes().await?;
        let parsed: T = serde_json::from_slice(&response_text)?;
        debug!("Parsed response successfully");

        Ok(parsed)
    }

    async fn send_signed_api<T: DeserializeOwned>(
        &self,
        method: Method,
        endpoint: &str,
        query_params: HashMap<&'static str, String>,
    ) -> Result<T, BinanceClientError> {
        let timestamp = self.get_timestamp();

        let query_str = query_params
            .iter()
            .fold(format!("timestamp={}", timestamp), |acc, (key, value)| {
                format!("{}&{}={}", acc, key, value)
            });

        let signature = self.sign_query(&query_str).await?;
        let url = format!(
            "{}{}?{}&signature={}",
            self.base_url, endpoint, query_str, signature
        );

        debug!("GET - Request URL: {}", url);
        let response = self.rest_client.request(method, &url).send().await?;
        debug!("GET- Response status: {}", response.status());

        if !response.status().is_success() {
            let error_text = response.text().await?;
            warn!("GET - Error response: {}", error_text);
            return Err(BinanceClientError::ApiError(error_text));
        }

        let response_text = response.bytes().await?;
        let parsed: T = serde_json::from_slice(&response_text)?;
        debug!("GET - Parsed response successfully");

        Ok(parsed)
    }

    /// Get account information
    pub async fn get_account_info(&self) -> Result<AccountInfo, BinanceClientError> {
        let endpoint = "/api/v3/account";
        let query_params: HashMap<&'static str, String> = HashMap::new();

        self.send_signed_api::<AccountInfo>(Method::GET, endpoint, query_params)
            .await
    }

    pub async fn market_buy(
        &self,
        symbol: &str,
        quantity: &str,
    ) -> Result<OrderResponse, BinanceClientError> {
        let endpoint = "/api/v3/order";
        let query_params = [
            ("symbol", symbol.into()),
            ("side", "BUY".into()),
            ("type", "MARKET".into()),
            ("quantity", quantity.into()),
        ]
        .into_iter()
        .collect();

        self.send_signed_api::<OrderResponse>(Method::POST, endpoint, query_params)
            .await
    }

    pub async fn market_sell(
        &self,
        symbol: &str,
        quantity: &str,
    ) -> Result<OrderResponse, BinanceClientError> {
        let endpoint = "/api/v3/order";
        let query_params = [
            ("symbol", symbol.into()),
            ("side", "SELL".into()),
            ("type", "MARKET".into()),
            ("quantity", quantity.into()),
        ]
        .into_iter()
        .collect();

        self.send_signed_api::<OrderResponse>(Method::POST, endpoint, query_params)
            .await
    }

    pub async fn convert_asset(
        &self,
        from_asset: &str,
        to_asset: &str,
        amount: &str,
    ) -> Result<Value, BinanceClientError> {
        let endpoint = "/sapi/v1/convert/trade";
        let query_params = [
            ("fromAsset", from_asset.into()),
            ("toAsset", to_asset.into()),
            ("fromAmount", amount.into()),
        ]
        .into_iter()
        .collect();

        self.send_signed_api::<Value>(Method::POST, endpoint, query_params)
            .await
    }

    pub async fn get_current_btc_price() -> Result<f64, BinanceClientError> {
        let endpoint = "/api/v3/avgPrice";
        let query_params = [("symbol", "BTCUSDT".into())].into_iter().collect();

        let response: SymbolAveragePrice =
            Self::send_unauth_api(TESTNET_URL.to_string(), Method::GET, endpoint, query_params)
                .await?;

        response.price.parse().map_err(|e| {
            BinanceClientError::Unknown(format!("failed to parse the BTC price as f32: {e:?}"))
        })
    }
}
