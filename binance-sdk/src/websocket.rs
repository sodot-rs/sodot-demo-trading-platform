//! # WebSocket Client for Exchange APIs
//!
//! This module provides a client for interacting with exchange WebSocket APIs,
//! specifically focused on Binance WebSocket API v3.
//!
//! ### Features
//! - WebSocket connection management
//! - Authentication using Ed25519 signatures
//! - Message handling and subscription management
//! - Order placement and balance retrieval
//! - Trading strategy execution
//!

use crate::{
    error::BinanceError,
    models::{
        AccountInfo, AccountStatusParams, AuthParams, BinanceRequest, BinanceWSResponse,
        OrderResponse, PlaceMarketOrderParams, SplitSink, WebSocketConnection,
    },
    signer::BinanceRequestSigner,
    utils::get_timestamp,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use futures_util::SinkExt;
use futures_util::StreamExt;
use serde::Serialize;
use std::{collections::HashMap, sync::Arc, time::Duration};
use tokio::time::timeout;
use tokio::{
    sync::{mpsc, oneshot, Mutex},
    try_join,
};

use tokio_tungstenite::tungstenite::Error as WsError;
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage, WebSocketStream};
use tracing::{debug, error, info, warn};
use uuid::Uuid;

const BINANCE_WS_ENDPOINT: &str = "wss://ws-api.testnet.binance.vision/ws-api/v3";

impl WebSocketConnection {
    pub fn new(
        // Sink (output) for sending messages to the WebSocket
        websocket_message_writer: SplitSink,
        // Channel sender for queuing messages
        message_queue_sender: mpsc::Sender<String>,
    ) -> Self {
        Self {
            writer: websocket_message_writer,
            tx: message_queue_sender,
        }
    }

    pub async fn send(&self, msg: String) -> Result<(), mpsc::error::SendError<String>> {
        self.tx.send(msg).await
    }

    pub async fn send_ws_message(&mut self, msg: WsMessage) -> Result<(), WsError> {
        self.writer.send(msg).await
    }
}

/// A WebSocket client for interacting with the Binance API.
struct WebSocketInner {
    response_subscribers: Mutex<HashMap<String, oneshot::Sender<String>>>,
    conn: Option<Mutex<WebSocketConnection>>,
}

#[derive(Clone)]
pub struct BinanceWebSocketStream {
    inner: Arc<WebSocketInner>,
}

impl BinanceWebSocketStream {
    pub async fn connect<S: BinanceRequestSigner + Clone>(
        api_key: String,
        signer: S,
        base_url: Option<String>,
    ) -> Result<Self, BinanceError> {
        let endpoint = base_url.unwrap_or_else(|| BINANCE_WS_ENDPOINT.to_string());

        info!("Connecting to WebSocket API at: {}", endpoint);

        // Attempt to connect to the WebSocket endpoint
        let (ws_stream, _) = connect_async(&endpoint).await.map_err(|e| {
            error!("Failed to connect to WebSocket API at {}: {}", endpoint, e);
            BinanceError::WebSocketError(format!("Connection failed: {}", e))
        })?;

        let (message_sender, message_receiver) = mpsc::channel::<String>(100);
        let (ws_writer, ws_reader) = ws_stream.split();
        let inner = Arc::new(WebSocketInner {
            response_subscribers: Mutex::new(HashMap::new()),
            conn: Some(Mutex::new(WebSocketConnection::new(
                ws_writer,
                message_sender,
            ))),
        });

        let client = Self { inner };
        // Create a clone of the client to be used in the spawned task.
        // The task needs its own owned instance to ensure it can outlive
        // the 'connect' function, while still sharing access to the underlying
        // WebSocket state via the Arc.
        let client_clone = client.clone();

        tokio::spawn(async move {
            let _ = tokio::join!(
                client_clone.handle_conn(ws_reader),
                client_clone.handle_commands(message_receiver)
            );
        });

        client.authenticate(api_key, signer).await.map_err(|e| {
            error!("Authentication failed: {}", e);
            BinanceError::WebSocketError(format!("Authentication failed: {}", e))
        })?;
        Ok(client)
    }

    async fn authenticate<S: BinanceRequestSigner + Clone>(
        &self,
        api_key: String,
        signer: S,
    ) -> Result<(), BinanceError> {
        let timestamp = get_timestamp();
        let payload = format!("apiKey={}&timestamp={}", api_key, timestamp);
        let signature = signer.sign(&payload).await?;
        let signature_base64 = STANDARD.encode(&signature);

        let params = AuthParams {
            api_key,
            timestamp: timestamp.to_string(),
            signature: signature_base64,
        };

        self.send_request("session.logon", params)
            .await
            .map_err(|e| {
                error!("Failed to send authentication request: {}", e);
                BinanceError::WebSocketError(format!("Authentication request failed: {}", e))
            })?;

        info!("WebSocket connection authenticated");

        Ok(())
    }

    pub async fn place_market_order(
        &self,
        symbol: &str,
        side: &str,
        quantity: String,
    ) -> Result<OrderResponse, BinanceError> {
        let timestamp = get_timestamp();
        let params = PlaceMarketOrderParams {
            symbol: symbol.to_string(),
            side: side.to_string(),
            order_type: "MARKET".to_string(),
            quantity,
            timestamp,
        };
        let mut order_response = self.send_request("order.place", params).await?;

        if let Some(result_value) = order_response.result.as_mut() {
            if let Some(obj) = result_value.as_object_mut() {
                obj.insert("executionTime".to_string(), serde_json::json!(timestamp));
            }
        }
        order_response.process()
    }

    pub async fn get_balance(&self) -> Result<AccountInfo, BinanceError> {
        let timestamp = get_timestamp();
        let params = AccountStatusParams {
            timestamp,
            recv_window: 5000,
        };

        let account_response = self.send_request("account.status", params).await?;
        account_response.process()
    }

    pub async fn execute_trading_strategy(
        &self,
        symbol: &str,
        quantity: String,
    ) -> Result<Vec<OrderResponse>, BinanceError> {
        // The strategy consists of:
        // 1. Place a BUY order
        // 3. Place a SELL order
        // 5. Place another BUY order
        // The results of each order will be collected and returned.
        let symbol = symbol.to_string();

        info!("Preparing trading strategy orders...");
        let buy1_future = self.place_market_order(&symbol, "BUY", quantity.clone());
        let sell_future = self.place_market_order(&symbol, "SELL", quantity.clone());
        let buy2_future = self.place_market_order(&symbol, "BUY", quantity);

        info!("Executing all orders concurrently...");
        let (buy1_result, sell_result, buy2_result) =
            try_join!(buy1_future, sell_future, buy2_future)?;

        let results = vec![buy1_result, sell_result, buy2_result];

        Ok(results)
    }

    async fn handle_conn(
        &self,
        mut incoming_message_stream: futures_util::stream::SplitStream<
            WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
        >,
    ) -> Result<(), BinanceError> {
        loop {
            match incoming_message_stream.next().await {
                Some(Ok(WsMessage::Text(data))) => {
                    let binance_response: BinanceWSResponse =
                        serde_json::from_str(&data).map_err(|e| {
                            error!("Failed to deserialize WebSocket message: {}", e);
                            BinanceError::WebSocketError(format!("Deserialization error: {}", e))
                        })?;

                    let mut handlers = self.inner.response_subscribers.lock().await;
                    if let Some(response_sender) = handlers.remove(&binance_response.id) {
                        let _ = response_sender.send(data.to_string());
                    } else {
                        warn!("No handler found for response ID: {}", binance_response.id);
                    }
                }
                Some(Ok(WsMessage::Close(frame))) => {
                    info!("WebSocket connection closed: {:?}", frame);
                }
                Some(Err(e)) => {
                    error!("WebSocket error: {}", e);
                    return Err(BinanceError::WebSocketError(format!(
                        "WebSocket error: {}",
                        e
                    )));
                }
                None => {
                    info!("WebSocket connection closed");
                    return Ok(());
                }
                _ => {}
            }
        }
    }

    async fn handle_commands(&self, mut message_receiver: mpsc::Receiver<String>) {
        if let Some(connection) = &self.inner.conn {
            while let Some(text) = message_receiver.recv().await {
                let mut connection_handle = connection.lock().await;
                if let Err(e) = connection_handle
                    .send_ws_message(WsMessage::Text(text.into()))
                    .await
                {
                    error!("Failed to send message: {}", e);
                    break;
                }
            }
        }
        debug!("Channel closed, stopping WebSocket handler");
    }

    async fn send_request<T: Serialize>(
        &self,
        method: &str,
        params: T,
    ) -> Result<BinanceWSResponse, BinanceError> {
        let request_id = Uuid::new_v4().to_string();
        let (response_sender, response_receiver) = oneshot::channel();

        {
            let mut handlers = self.inner.response_subscribers.lock().await;
            handlers.insert(request_id.clone(), response_sender);
        }

        let request = BinanceRequest {
            id: request_id,
            method: method.to_string(),
            params,
        };

        let request_json = serde_json::to_string(&request)?;
        self.send_message(&request_json).await?;

        match timeout(Duration::from_secs(30), response_receiver).await {
            Ok(result) => match result {
                Ok(response_text) => Ok(serde_json::from_str(&response_text).map_err(|e| {
                    BinanceError::WebSocketError(format!("Failed to deserialize response: {}", e))
                })?),

                Err(_) => Err(BinanceError::WebSocketError(
                    "Response channel closed".into(),
                )),
            },
            Err(e) => Err(BinanceError::WebSocketError(format!(
                "Request timeout - no response within 30 seconds for method '{}': {}",
                method, e
            ))),
        }
    }

    async fn send_message(&self, message: &str) -> Result<(), BinanceError> {
        if let Some(connection) = &self.inner.conn {
            let connection_handle = connection.lock().await;
            connection_handle
                .send(message.to_string())
                .await
                .map_err(|e| {
                    error!("Failed to send message: {}", e);
                    BinanceError::WebSocketError(format!("Send failed: {}", e))
                })?;
            Ok(())
        } else {
            Err(BinanceError::WebSocketError(
                "WebSocket not connected".to_string(),
            ))
        }
    }
}
