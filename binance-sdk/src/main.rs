use binance_sdk::{BinanceRestClient, HmacSha256Signer};
use dotenv::dotenv;
use std::{env, error::Error};

/// This example demonstrates how to use the Binance SDK to place a market buy and sell order using the Binance REST API with HMAC.

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenv().ok();

    let api_key = env::var("BINANCE_API_KEY").expect("BINANCE_API_KEY not set");
    let secret_key = env::var("BINANCE_SECRET_KEY").expect("BINANCE_SECRET_KEY not set");

    // Create a "normal" signer with the secret key in it
    // This is a simple HMAC signer that uses the secret key to sign requests
    // In the backend, we'll show how to use a secure MPC signer
    let signer = HmacSha256Signer::new(secret_key.as_bytes());

    // Create the binance API client with the API key (the identifier, which is not a secret) and a request signer that contains the secret key
    let client = BinanceRestClient::new(&api_key, signer, None)?;

    println!("Fetching account balance...");
    let account = client.get_account_info().await?;
    println!("Available balances:");
    for balance in account
        .balances
        .iter()
        .filter(|b| b.free.parse::<f64>().unwrap_or(0.0) > 0.0)
    {
        println!(
            "Asset: {}, Free: {}, Locked: {}",
            balance.asset, balance.free, balance.locked
        );
    }

    let symbol = "BTCUSDT";
    let quantity = "0.001";

    println!("\nPlacing buy order for {} {}...", quantity, symbol);
    let buy_order = client.market_buy(symbol, quantity).await?;
    println!(
        "Buy order placed successfully: \n  - Order ID: {}\n  - Status: {}\n  - Price: {}\n  - Quantity: {}",
        buy_order.order_id, buy_order.status, buy_order.price, buy_order.orig_qty
    );

    println!("\nPlacing sell order for {} {}...", quantity, symbol);
    let sell_order = client.market_sell(symbol, quantity).await?;
    println!(
        "Sell order placed successfully: \n  - Order ID: {}\n  - Status: {}\n  - Price: {}\n  - Quantity: {}",
        sell_order.order_id, sell_order.status, sell_order.price, sell_order.orig_qty
    );

    println!("\nFetching updated account balance after trades...");
    let updated_account = client.get_account_info().await?;
    println!("Updated balances:");
    for balance in updated_account
        .balances
        .iter()
        .filter(|b| b.free.parse::<f64>().unwrap_or(0.0) > 0.0)
    {
        println!(
            "Asset: {}, Free: {}, Locked: {}",
            balance.asset, balance.free, balance.locked
        );
    }

    // get the latest price for a btc
    println!("\nFetching latest BTC price...");
    let btc_price = BinanceRestClient::<HmacSha256Signer>::get_current_btc_price().await?;
    println!("Latest BTC price: {}", btc_price);

    Ok(())
}
