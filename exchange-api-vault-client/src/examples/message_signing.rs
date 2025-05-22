//! # Message Signing Example
//!
//! This example demonstrates how to sign messages using keys managed within a cluster.
//! It covers the process of signing a message with a previously imported key and verifying
//! the signature.
//!
//! ## Overview
//!
//! This example illustrates:
//! - Initializing a cluster with proper configuration
//! - Importing cryptographic keys into the cluster
//! - Signing messages using cluster-managed keys
//!

use crate::{
    cluster::Cluster, errors::VertexSdkError, examples::get_configured_cluster, types::Message,
};
use tokio;
use tracing::info;

/// Demonstrates the message signing functionality using a cluster-managed key.
///
/// This function shows the complete workflow of:
/// 1. Setting up a properly configured cluster
/// 2. Importing a key into the cluster
/// 3. Using the imported key to sign a message
///
/// # Errors
///
/// Returns a `VertexSdkError` if:
/// - Cluster initialization fails
/// - Key import operations fail
/// - Message signing operations fail
#[allow(unused)]
#[tokio::main]
async fn main() -> Result<(), VertexSdkError> {
    // Initialize logging for console output
    let _ = tracing_subscriber::fmt::try_init();

    // Set up cluster configuration
    let cluster_config = get_configured_cluster().await?;
    info!("Retrieved cluster configuration");

    // Initialize cluster with crypto capabilities
    let mut cluster = Cluster::new_from_config(cluster_config)?;
    info!("Cluster initialized with crypto permissions");

    // Replace these with actual key parts outputed by the web hmac-key-sharing sdk.
    // See https://docs.sodot.dev/exchange-api-vault/hmac-key-sharing-sdk for more details.
    let splitted_key = [
        "0076691cffdf927a3fccf6ba365e6f4675efcdc7969059120f9cfa7e1709b75d90d79f377661971e6f4162d07138ffc37e4462b041b348b38b7b65535406aaaf850072afe70e09f39b2a83240999f1f999e4072eb0172fbe9e21f275b276a01589dab054af6180e4d2866d44dd6b471d654263428bd66d42880dfd157efb00a31f0100",
        "0076691cffdf927a3fccf6ba365e6f4675efcdc7969059120f9cfa7e1709b75d90ed3fc1f203f406afe21ee4723da10e5d529834a4fc357de34cc6b0d34e9983e80a6367688806ecc9b734445c2f0713e465636b27420c8f3a8440f884aa446492b1eedd42937c837bd375407ad908da01e3dea0c0d1d79ebbd4436aa4f9b184e50200",
        "0076691cffdf927a3fccf6ba365e6f4675efcdc7969059120f9cfa7e1709b75d90ea73c5438be510db92253482411ec3a231faad49db1c03dabe1e0e7d1977ebe0613dee857afa8b60e22c40fb9d48d480c4de896c45b653095dfe875ea8f54368d0a19c20e78ffb801bda2488ddb1f718c307071c834e732ca84f984827e4d2040300"
    ].map(String::from);

    // Import cryptographic key into cluster
    let host_key_map = cluster
        .import_hmac_key_shares("key-name".into(), splitted_key)
        .await?;
    info!("Successfully imported key into cluster");

    // Sign a sample message
    let message = "Hello, world!";
    let signature = cluster.sign(&host_key_map, Message::from(message)).await?;
    info!("Message signed successfully: {:?}", signature);

    // Operation complete
    info!("Message signing demonstration completed successfully");
    Ok(())
}
