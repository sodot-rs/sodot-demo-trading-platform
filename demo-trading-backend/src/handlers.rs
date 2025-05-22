use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tracing::{debug, error, info, warn};

use crate::models::*;
use binance_sdk::{BinanceClient, BinanceRequestSigner};
use exchange_api_vault_client::{cluster::Cluster, types::ClusterKey};

#[derive(Clone)]
pub struct MpcClusterSigner {
    cluster: Cluster,
    cluster_key: ClusterKey,
}

impl MpcClusterSigner {
    fn new(cluster: Cluster, cluster_key: ClusterKey) -> Self {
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
        debug!("Signing with ClusterSigner: {}", payload);
        Ok(self.cluster.sign(&self.cluster_key, payload.into()).await?)
    }
}

// This client store is used to store the Binance clients for each user we handle.
// In real applications, you would probably want to use a real database to store the `cluster_key` ids for each user.
// For this demo, we use a simple in-memory store.
type ClientStore = HashMap<String, BinanceClient<MpcClusterSigner>>;

#[derive(Clone)]
pub struct AppState {
    pub clients: Arc<Mutex<ClientStore>>,
    pub vertex_cluster: Cluster,
}

pub fn init_app_state(vertex_cluster: Cluster) -> AppState {
    info!("Initializing app state");
    AppState {
        clients: Arc::new(Mutex::new(HashMap::new())),
        vertex_cluster,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BackendError {
    #[error("MPC Infra error: {0}")]
    VertexSdkError(#[from] exchange_api_vault_client::errors::VertexSdkError),

    #[error("Binance client error: {0}")]
    BinanceClientError(#[from] binance_sdk::BinanceClientError),

    #[error("Key ID {0} not found")]
    KeyNotFound(String),
}
impl BackendError {
    fn status_code(&self) -> StatusCode {
        match self {
            BackendError::VertexSdkError(_) => StatusCode::BAD_REQUEST,
            BackendError::BinanceClientError(_) => StatusCode::BAD_REQUEST,
            BackendError::KeyNotFound(_) => StatusCode::BAD_REQUEST,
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

pub async fn handle_import_key(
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
        .await?;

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
    let binance_client = BinanceClient::new(&req.api_key, signer, None)?;

    info!("Validating API key by getting account information");

    // It's important to validate the API key by making a request to the Binance API
    // before storing it in the client store.
    // That's the only way to know if the import was successful.

    match binance_client.get_account_info().await {
        Ok(_) => {
            info!("API key validated successfully");
            let mut store = state.clients.lock().expect("Failed to lock client store");
            store.insert(api_key_id.clone(), binance_client);

            info!("Successfully imported key with ID: {}", api_key_id);
            Ok(Json(ImportKeyResponse { api_key_id }))
        }
        Err(e) => {
            error!("API key validation failed: {}", e);
            Err(BackendError::BinanceClientError(
                anyhow::anyhow!("Invalid API key: {}", e).into(),
            ))
        }
    }
}

pub async fn handle_show_balance(
    State(state): State<AppState>,
    Query(params): Query<ApiKeyQuery>,
) -> Result<impl IntoResponse, BackendError> {
    info!(
        "Handling show balance request for key ID: {}",
        params.api_key_id
    );

    let client = {
        let store = state.clients.lock().unwrap();
        match store.get(&params.api_key_id).cloned() {
            Some(client) => client,
            None => {
                warn!("Client not found for key ID: {}", params.api_key_id);
                return Err(BackendError::KeyNotFound(params.api_key_id));
            }
        }
    };

    info!("Fetching account info from Binance");
    let account_info = client.get_account_info().await?;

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
                            * BinanceClient::<MpcClusterSigner>::get_current_btc_price().await?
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

pub async fn handle_buy(
    State(state): State<AppState>,
    Query(params): Query<ApiKeyQuery>,
    Json(payload): Json<BuyRequest>,
) -> Result<impl IntoResponse, BackendError> {
    info!("Handling buy request for key ID: {} with spend currency: {:?}, receive currency: {:?}, amount: {}", 
          params.api_key_id, payload.spend_currency, payload.receive_currency, payload.spend_amount);

    // Check for supported trading pairs
    let symbol = match (payload.spend_currency, payload.receive_currency) {
        (Currency::Usdt, Currency::Btc) => "BTCUSDT",
        _ => {
            warn!(
                "Unsupported trading pair: {:?}/{:?}",
                payload.spend_currency, payload.receive_currency
            );
            return Err(BackendError::BinanceClientError(
                anyhow::anyhow!(
                    "Only USDT/BTC trading pair is currently supported. not {:?}/{:?}",
                    payload.spend_currency,
                    payload.receive_currency
                )
                .into(),
            ));
        }
    };

    let client = {
        let store = state.clients.lock().unwrap();
        store
            .get(&params.api_key_id)
            .cloned()
            .ok_or(BackendError::KeyNotFound(params.api_key_id.clone()))?
    };

    match (payload.spend_currency, payload.receive_currency) {
        (Currency::Usdt, Currency::Btc) => {
            let btc_price = BinanceClient::<MpcClusterSigner>::get_current_btc_price().await?;
            let ratio = 1.0 / btc_price;
            let btc_amount = format!("{:.5}", payload.spend_amount * ratio);
            info!("Executing market buy: {}, amount: {}", symbol, btc_amount);

            match client.market_buy(symbol, &btc_amount).await {
                Ok(order) => {
                    let success = order.status == "FILLED";
                    info!("Market buy order completed with status: {}", order.status);
                    let message = if !success {
                        Some(format!("Order status: {}", order.status))
                    } else {
                        None
                    };

                    Ok(Json(BuyResponse { success, message }))
                }
                Err(e) => {
                    error!("Market buy order failed: {}", e);
                    Err(BackendError::BinanceClientError(e))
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
    Query(params): Query<ApiKeyQuery>,
    Json(payload): Json<SellRequest>,
) -> Result<impl IntoResponse, BackendError> {
    info!("Handling sell request for key ID: {} with spend currency: {:?}, receive currency: {:?}, amount: {}", 
          params.api_key_id, payload.spend_currency, payload.receive_currency, payload.spend_amount);

    let symbol = match (payload.spend_currency, payload.receive_currency) {
        (Currency::Btc, Currency::Usdt) => "BTCUSDT",
        _ => {
            warn!(
                "Unsupported trading pair: {:?}/{:?}",
                payload.spend_currency, payload.receive_currency
            );
            return Err(BackendError::BinanceClientError(
                anyhow::anyhow!("Only BTC to USDT trading is supported for now").into(),
            ));
        }
    };

    let client = {
        let store = state.clients.lock().unwrap();
        match store.get(&params.api_key_id).cloned() {
            Some(client) => client,
            None => {
                warn!("Client not found for key ID: {}", params.api_key_id);
                return Err(BackendError::KeyNotFound(params.api_key_id));
            }
        }
    };

    match (payload.spend_currency, payload.receive_currency) {
        (Currency::Btc, Currency::Usdt) => {
            let btc_amount = payload.spend_amount.to_string();
            info!("Executing market sell: {}, amount: {}", symbol, btc_amount);
            match client.market_sell(symbol, &btc_amount).await {
                Ok(order) => {
                    let success = order.status == "FILLED";
                    info!("Market sell order completed with status: {}", order.status);
                    let message = if !success {
                        Some(format!("Order status: {}", order.status))
                    } else {
                        None
                    };

                    Ok(Json(SellResponse { success, message }))
                }
                Err(e) => {
                    error!("Market sell order failed: {}", e);
                    Err(BackendError::BinanceClientError(e))
                }
            }
        }

        _ => {
            unreachable!("Unsupported trading pair for sell request already checked");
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
        return Err(BackendError::BinanceClientError(
            anyhow::anyhow!("Unsupported currency conversion").into(),
        ));
    }

    let current_btc_price = BinanceClient::<MpcClusterSigner>::get_current_btc_price().await?;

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
