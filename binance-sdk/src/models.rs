// This module contains the data structures used to represent the responses from the Binance API.

use serde::Deserialize;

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

/// Represents the response from a venue order
#[derive(Debug, Deserialize)]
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
}

/// Represents the response from the average price endpoint
#[derive(Debug, Deserialize)]
pub struct SymbolAveragePrice {
    pub mins: i32,
    pub price: String,
    #[serde(rename = "closeTime")]
    pub close_time: u64,
}
