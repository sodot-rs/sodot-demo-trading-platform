use crate::models::*;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use binance_sdk::{
    error::BinanceError, models::OrderResponse, BinanceRequestSigner, BinanceRestClient,
    BinanceWebSocketStream,
};
use exchange_api_vault_client::{
    cluster::Cluster,
    types::{AlgorithmTypes, ClusterKey, ResourceName},
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{debug, error, info, warn};

#[derive(Clone)]
pub struct MpcClusterSigner {
    cluster: Arc<Cluster>,
    cluster_key: ClusterKey,
}

impl MpcClusterSigner {
    fn new(cluster: Arc<Cluster>, cluster_key: ClusterKey) -> Self {
        debug!("Creating new MpcClusterSigner");
        Self {
            cluster,
            cluster_key,
        }
    }
}

// This is a custom signer that uses the Vertex SDK to sign requests using the vertex cluster.
// It uses the cluster key to sign the payload and returns the signature bytes.
// This is a secure way to sign requests without exposing the secret key.

impl BinanceRequestSigner for MpcClusterSigner {
    async fn sign(&self, payload: &str) -> Result<Vec<u8>, anyhow::Error> {
        debug!(
            "Signing with ClusterSigner using {:?}: {}",
            self.cluster_key.get_algorithm(),
            payload
        );
        Ok(self.cluster.sign(&self.cluster_key, payload.into()).await?)
    }
}

pub(crate) enum ClientType {
    Rest(BinanceRestClient<MpcClusterSigner>),
    WebSocket(BinanceWebSocketStream),
}

// This client store is used to store the Binance clients for each user we handle.
// In real applications, you would probably want to use a real database to store the `cluster_key` ids for each user.
// For this demo, we use a simple in-memory store.
type ClientStore = HashMap<String, ClientType>;

#[derive(Clone)]
pub struct AppState {
    pub clients: Arc<Mutex<ClientStore>>,
    pub vertex_cluster: Arc<Cluster>,
}

pub fn init_app_state(vertex_cluster: Cluster) -> AppState {
    info!("Initializing app state");
    AppState {
        clients: Arc::new(Mutex::new(HashMap::new())),
        vertex_cluster: vertex_cluster.into(),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("MPC Infra error: {0}")]
    VertexSdkError(#[from] exchange_api_vault_client::errors::VertexSdkError),

    #[error("Binance error: {0}")]
    BinanceError(#[from] BinanceError),

    #[error("Key ID {0} not found")]
    KeyNotFound(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),
}
impl BackendError {
    fn status_code(&self) -> StatusCode {
        match self {
            BackendError::VertexSdkError(_) => StatusCode::BAD_REQUEST,
            BackendError::BinanceError(_) => StatusCode::BAD_REQUEST,
            BackendError::KeyNotFound(_) => StatusCode::BAD_REQUEST,
            BackendError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
        }
    }
}

impl IntoResponse for BackendError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status_code();
        let body = Json(serde_json::json!({
            "error": self.to_string(),
        }));

        (status, body).into_response()
    }
}

pub async fn handle_ws_login(
    State(state): State<AppState>,
    Json(req): Json<WsLoginRequest>,
) -> Result<impl IntoResponse, BackendError> {
    let cluster_key = state
        .vertex_cluster
        .create_key_mapping(req.key_name.into())?
        .with_algorithm(AlgorithmTypes::Ed25519);

    let signer = MpcClusterSigner::new(state.vertex_cluster.clone(), cluster_key);

    let ws_stream = BinanceWebSocketStream::connect(req.binance_api_key.clone(), signer, None)
        .await
        .map_err(|e| {
            error!("WebSocket connection failed: {}", e);
            BackendError::BinanceError(e)
        })?;

    let connection_id = uuid::Uuid::new_v4().to_string();

    {
        let mut clients = state.clients.lock().await;
        clients.insert(connection_id.clone(), ClientType::WebSocket(ws_stream));
    }

    Ok(Json(WsLoginResponse {
        status: "connected".into(),
        connection_id,
        message: "WebSocket connection established and authenticated".into(),
    }))
}

pub async fn handle_ws_trading_strategy(
    State(state): State<AppState>,
    params: BinanceRequest,
    Json(req): Json<TradingStrategyRequest>,
) -> Result<impl IntoResponse, BackendError> {
    let connection_id = match params {
        BinanceRequest::WebSocket(req) => req.connection_id,
        _ => {
            error!("Invalid request type for WebSocket disconnect");
            return Err(BackendError::InvalidRequest(
                "Expected WebSocket request".into(),
            ));
        }
    };
    let results = {
        let store = state.clients.lock().await;
        let client_type = store.get(&connection_id).ok_or_else(|| {
            error!("WebSocket connection not found for ID: {}", connection_id);
            BackendError::InvalidRequest("WebSocket connection not found".into())
        })?;

        match client_type {
            ClientType::WebSocket(ws_client) => ws_client
                .execute_trading_strategy(req.symbol.as_str(), req.quantity.to_string())
                .await
                .map_err(|e| {
                    error!("Trading strategy execution failed: {}", e);
                    BackendError::BinanceError(e)
                }),
            _ => {
                error!("Client with ID {} is not a WebSocket client", connection_id);
                Err(BackendError::InvalidRequest(
                    "Client is not a WebSocket".into(),
                ))
            }
        }
    }?;

    Ok(Json(TradingStrategyResponse {
        status: "completed".into(),
        message: "Trading strategy executed successfully".into(),
        results,
    }))
}

pub async fn handle_ws_disconnect(
    State(state): State<AppState>,
    params: BinanceRequest,
) -> Result<impl IntoResponse, BackendError> {
    let req = match params {
        BinanceRequest::WebSocket(req) => req,
        _ => {
            error!("Invalid request type for WebSocket disconnect");
            return Err(BackendError::InvalidRequest(
                "Expected WebSocket request".into(),
            ));
        }
    };
    let mut clients = state.clients.lock().await;
    clients.remove(&req.connection_id).ok_or_else(|| {
        error!(
            "WebSocket connection not found for ID: {}",
            req.connection_id
        );
        BackendError::InvalidRequest("WebSocket connection not found".into())
    })?;
    info!(
        "Removed WebSocket connection with ID: {}",
        req.connection_id
    );

    Ok(Json(WsDisconnectResponse {
        success: true,
        message: Some("WebSocket connection closed successfully".to_string()),
    }))
}

pub async fn handle_import_secret(
    State(state): State<AppState>,
    Json(req): Json<ImportKeyRequest>,
) -> Result<impl IntoResponse, BackendError> {
    info!("Handling import key request");
    let api_key_id = uuid::Uuid::new_v4().to_string();
    debug!(
        "Generated a unique identifier for that API Key: {}",
        api_key_id
    );

    info!("Importing HMAC key shares");
    let cluster_key = state
        .vertex_cluster
        .import_hmac_key_shares(api_key_id.clone().into(), req.secret_shares)
        .await?
        .with_algorithm(AlgorithmTypes::HmacSha256);

    // This is the name of the policy that will be attached to the imported key.
    // This policy is already created in the Vertex cluster and can be attached to the key.
    // For more information on how to create a policy, see https://docs.sodot.dev/vertex/policies/overview.
    let policy_name = "limit-half-btc-orders".into();

    state
        .vertex_cluster
        .attach_policy_to_cluster_key(policy_name, &cluster_key)
        .await?;

    /*
     * NOTE: Instead of using an insecure HMAC signer that requires the secret key to be available fully on the trading machine,
     * we use a secure signer that uses the Vertex SDK to sign requests using the vertex cluster.
     */
    // let signer = HmacSigner::new("52bnkenkh9bua04lYwdm7PGeYagGi2GGN8YL4DVGrJsZkRGUi5qesJHuorgk0YKc");
    let signer = MpcClusterSigner::new(state.vertex_cluster, cluster_key);

    info!(
        "Creating a Binance client with the imported key: {}",
        api_key_id
    );
    let binance_client = BinanceRestClient::<MpcClusterSigner>::new(&req.api_key, signer, None)?;

    info!("Validating API key by getting account information");

    // It's important to validate the API key by making a request to the Binance API
    // before storing it in the client store.
    // That's the only way to know if the import was successful.

    match binance_client.get_account_info().await {
        Ok(_) => {
            info!("API key validated successfully");
            let mut store = state.clients.lock().await;
            store.insert(api_key_id.clone(), ClientType::Rest(binance_client));

            info!("Successfully imported key with ID: {}", api_key_id);
            Ok(Json(ImportKeyResponse { api_key_id }))
        }
        Err(e) => {
            error!("API key validation failed: {}", e);
            Err(BackendError::BinanceError(
                anyhow::anyhow!("Invalid API key: {}", e).into(),
            ))
        }
    }
}

pub async fn handle_generate_key(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, BackendError> {
    let key_name: ResourceName = uuid::Uuid::new_v4().to_string().into();
    info!("Generating Ed25519 key with name: {}", key_name);

    let (pubkey_pem, _) = state
        .vertex_cluster
        .generate_ed25519_key(key_name.clone())
        .await?;

    info!("Successfully generated Ed25519 key: {}", key_name.clone());

    Ok(Json(GenerateKeyResponse {
        pubkey_pem: pubkey_pem,
        key_name: key_name.to_string(),
        message:
            "This public key needs to be registered with Binance to enable WebSocket authentication"
                .to_string(),
    }))
}

pub async fn handle_show_balance(
    State(state): State<AppState>,
    params: BinanceRequest,
) -> Result<Json<BalanceResponse>, BackendError> {
    let account_info = {
        let store = state.clients.lock().await;
        let client_id = params.client_id();
        let client_type = match store.get(client_id) {
            Some(client) => client,
            None => {
                error!("Client not found for ID: {}", client_id);
                return Err(BackendError::KeyNotFound(client_id.to_string()));
            }
        };

        match client_type {
            ClientType::Rest(rest_client) => {
                info!("Fetching account info from Binance REST API");
                rest_client.get_account_info().await?
            }
            ClientType::WebSocket(ws_client) => {
                info!("Fetching account info from Binance WebSocket");
                ws_client.get_balance().await.map_err(|e| {
                    error!("Failed to get balance via WebSocket: {}", e);
                    BackendError::BinanceError(e)
                })?
            }
        }
    };

    debug!("Successfully retrieved account info");
    let mut total_usdt = 0.0;
    let mut detailed = HashMap::new();

    for balance in &account_info.balances {
        if balance.asset != "BTC" && balance.asset != "USDT" {
            // Skip non-BTC/USDT assets for this demo
            continue;
        }

        if let (Ok(free), Ok(locked)) = (balance.free.parse::<f64>(), balance.locked.parse::<f64>())
        {
            let total = free + locked;
            if total > 0.0 {
                debug!(
                    "Found balance for asset {}: free={}, locked={}",
                    balance.asset, free, locked
                );
                let currency = match balance.asset.as_str() {
                    "BTC" => Currency::Btc,
                    "USDT" => Currency::Usdt,
                    _ => continue,
                };

                detailed.insert(currency, total);

                match currency {
                    Currency::Btc => {
                        total_usdt += total
                            * BinanceRestClient::<MpcClusterSigner>::get_current_btc_price().await?
                    }
                    Currency::Usdt => total_usdt += total,
                    _ => {}
                }
            }
        }
    }

    info!("Returning balance with total USD amount: {}", total_usdt);

    Ok(Json(BalanceResponse {
        total_amount: total_usdt,
        amount_currency: Currency::Usd,
        detailed,
    }))
}

async fn place_order(
    state: &AppState,
    params: &BinanceRequest,
    symbol: &str,
    side: &str,
    btc_amount: String,
) -> Result<OrderResponse, BackendError> {
    let client_id = params.client_id();
    let store = state.clients.lock().await;
    let client = store
        .get(client_id)
        .ok_or(BackendError::KeyNotFound(client_id.to_string()))?;

    match client {
        ClientType::Rest(rest_client) => {
            info!("Using API Key for order placement");
            if side == "BUY" {
                rest_client
                    .market_buy(symbol, &btc_amount)
                    .await
                    .map_err(BackendError::BinanceError)
            } else {
                rest_client
                    .market_sell(symbol, &btc_amount)
                    .await
                    .map_err(BackendError::BinanceError)
            }
        }
        ClientType::WebSocket(ws_client) => {
            info!("Using WebSocket for order placement");
            let order_response = ws_client
                .place_market_order(symbol, side, btc_amount)
                .await
                .map_err(BackendError::BinanceError)?;
            Ok(order_response)
        }
    }
}

pub async fn handle_buy(
    State(state): State<AppState>,
    params: BinanceRequest,
    Json(payload): Json<BuyRequest>,
) -> Result<Json<BuyResponse>, BackendError> {
    info!("Handling buy request");
    // Check for supported trading pairs
    let symbol = match (payload.spend_currency, payload.receive_currency) {
        (Currency::Usdt, Currency::Btc) => "BTCUSDT",
        _ => {
            warn!(
                "Unsupported trading pair: {:?}/{:?}",
                payload.spend_currency, payload.receive_currency
            );
            return Err(BackendError::InvalidRequest(
                anyhow::anyhow!(
                    "Only USDT/BTC trading pair is currently supported. not {:?}/{:?}",
                    payload.spend_currency,
                    payload.receive_currency
                )
                .to_string(),
            ));
        }
    };
    match (payload.spend_currency, payload.receive_currency) {
        (Currency::Usdt, Currency::Btc) => {
            let btc_price = BinanceRestClient::<MpcClusterSigner>::get_current_btc_price().await?;
            let ratio = 1.0 / btc_price;
            let btc_amount = format!("{:.5}", payload.spend_amount * ratio);
            info!("Executing market buy: {}, amount: {}", symbol, btc_amount);

            let order_result = place_order(&state, &params, symbol, "BUY", btc_amount).await;

            match order_result {
                Ok(order) => {
                    let status = order.status;
                    let success = status == "FILLED" || status == "200";
                    info!("Market buy order completed with status: {}", status);
                    let message = Some("Successful market buy order".to_string());
                    Ok(Json(BuyResponse { success, message }))
                }
                Err(e) => {
                    error!("Market buy order failed: {}", e);
                    let message = Some(format!("Market buy order failed: {}", e));
                    Ok(Json(BuyResponse {
                        success: false,
                        message,
                    }))
                }
            }
        }
        _ => {
            unreachable!("Unsupported trading pair for buy request already checked");
        }
    }
}

pub async fn handle_sell(
    State(state): State<AppState>,
    params: BinanceRequest,
    Json(payload): Json<SellRequest>,
) -> Result<Json<SellResponse>, BackendError> {
    info!("Handling sell request");
    let symbol = match (payload.spend_currency, payload.receive_currency) {
        (Currency::Btc, Currency::Usdt) => "BTCUSDT",
        _ => {
            warn!(
                "Unsupported trading pair: {:?}/{:?}",
                payload.spend_currency, payload.receive_currency
            );
            return Err(BackendError::InvalidRequest(
                anyhow::anyhow!("Only BTC to USDT trading is supported for now").to_string(),
            ));
        }
    };

    let btc_amount = payload.spend_amount;
    info!("Executing market sell: {}, amount: {}", symbol, btc_amount);

    let order_result = place_order(&state, &params, symbol, "SELL", btc_amount.to_string()).await;

    match order_result {
        Ok(order) => {
            let status = order.status;
            let success = status == "FILLED" || status == "200";
            info!("Market sell order completed with status: {}", status);
            let message = Some("Successful market sell order".to_string());
            Ok(Json(SellResponse { success, message }))
        }
        Err(e) => {
            error!("Market sell order failed: {}", e);
            let message = Some(format!("Market sell order failed: {}", e));
            Ok(Json(SellResponse {
                success: false,
                message,
            }))
        }
    }
}

pub async fn handle_convert_balance(
    Path(receive_currency): Path<String>,
    Query(params): Query<ConvertQuery>,
) -> Result<impl IntoResponse, BackendError> {
    info!(
        "Handling convert balance request: {} to {}",
        params.spend_currency, receive_currency
    );

    let spend_currency_str = params.spend_currency.to_uppercase();
    let receive_currency_str = receive_currency.to_uppercase();

    if (spend_currency_str != "BTC" && spend_currency_str != "USDT")
        || (receive_currency_str != "BTC" && receive_currency_str != "USDT")
    {
        warn!(
            "Unsupported currency conversion: {} to {}",
            spend_currency_str, receive_currency_str
        );
        return Err(BackendError::BinanceError(
            anyhow::anyhow!("Unsupported currency conversion").into(),
        ));
    }

    let current_btc_price = BinanceRestClient::<MpcClusterSigner>::get_current_btc_price().await?;

    let ratio = if spend_currency_str == "BTC" && receive_currency_str == "USDT" {
        current_btc_price
    } else if spend_currency_str == "USDT" && receive_currency_str == "BTC" {
        1.0 / current_btc_price
    } else {
        1.0
    };

    info!("Conversion ratio calculated: {}", ratio);

    Ok(Json(ConvertResponse {
        receive_ratio: ratio,
    }))
}

pub async fn handle_health_check(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, BackendError> {
    match state.vertex_cluster.health_check().await {
        Ok(()) => {
            info!("Vertex cluster is healthy");
            Ok(Json(HealthCheckResponse { status: "ok" }))
        }
        Err(e) => {
            error!("Vertex cluster health check failed: {}", e);
            return Err(BackendError::VertexSdkError(e));
        }
    }
}
