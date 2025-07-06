use reqwest::{
    header::{HeaderMap, HeaderValue},
    Client, Method,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::HashMap;
use tracing::{debug, warn};

use crate::{
    error::BinanceError,
    models::{AccountInfo, OrderResponse, SymbolAveragePrice},
    utils::get_timestamp,
    BinanceRequestSigner,
};

const TESTNET_URL: &str = "https://testnet.binance.vision";

#[derive(Clone)]
pub struct BinanceRestClient<S: BinanceRequestSigner + Clone> {
    signer: S,
    rest_client: Client,
    base_url: String,
}

impl<S: BinanceRequestSigner + Clone> BinanceRestClient<S> {
    /// Create a new BinanceClient instance
    /// If `base_url` is None, it defaults to the testnet URL.
    pub fn new(api_key: &str, signer: S, base_url: Option<String>) -> Result<Self, BinanceError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "X-MBX-APIKEY",
            HeaderValue::from_str(api_key).expect("API key must be valid UTF-8"),
        );

        let client = Client::builder().default_headers(headers).build()?;

        Ok(BinanceRestClient {
            signer,
            rest_client: client,
            base_url: base_url.unwrap_or_else(|| TESTNET_URL.to_string()),
        })
    }

    async fn sign_query(&self, params: &str) -> Result<String, BinanceError> {
        Ok(hex::encode(self.signer.sign(params).await?))
    }

    async fn send_unauth_api<T: DeserializeOwned>(
        base_url: String,
        method: Method,
        endpoint: &str,
        query_params: HashMap<&'static str, String>,
    ) -> Result<T, BinanceError> {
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
            return Err(BinanceError::ApiError(error_text));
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
    ) -> Result<T, BinanceError> {
        let timestamp = get_timestamp();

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
            return Err(BinanceError::ApiError(error_text));
        }

        let response_text = response.bytes().await?;
        let parsed: T = serde_json::from_slice(&response_text)?;
        debug!("GET - Parsed response successfully");

        Ok(parsed)
    }

    /// Get account information
    pub async fn get_account_info(&self) -> Result<AccountInfo, BinanceError> {
        let endpoint = "/api/v3/account";
        let query_params: HashMap<&'static str, String> = HashMap::new();

        self.send_signed_api::<AccountInfo>(Method::GET, endpoint, query_params)
            .await
    }

    pub async fn market_buy(
        &self,
        symbol: &str,
        quantity: &str,
    ) -> Result<OrderResponse, BinanceError> {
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
    ) -> Result<OrderResponse, BinanceError> {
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
    ) -> Result<Value, BinanceError> {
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

    pub async fn get_current_btc_price() -> Result<f64, BinanceError> {
        let endpoint = "/api/v3/avgPrice";
        let query_params = [("symbol", "BTCUSDT".into())].into_iter().collect();

        let response: SymbolAveragePrice =
            Self::send_unauth_api(TESTNET_URL.to_string(), Method::GET, endpoint, query_params)
                .await?;

        response.price.parse().map_err(|e| {
            BinanceError::Unknown(format!("failed to parse the BTC price as f32: {e:?}"))
        })
    }
}
