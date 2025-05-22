//! # Cluster Setup and Configuration Example
//!
//! This example demonstrates how to set up, configure, and manage a cluster using the SDK.
//! It illustrates the complete lifecycle of cluster management, including:
//!
//! - Initializing a new cluster with multiple vertices
//! - Configuring the cluster with administrative credentials
//! - Performing health checks to verify cluster operation
//! - Exporting and importing cluster configurations
//!
//! ## Configuration Export Format
//!
//! The exported configuration contains all necessary information to reconstruct
//! the cluster object, including vertex addresses, authentication tokens, and cluster settings.
//! This configuration can be safely stored and used to initialize new cluster instances.
//! Notice: this configuration contains API Keys for the vertices and in real-world senarios you would want to keep it safe in a secret manager of some kind.

use crate::{
    cluster::Cluster,
    errors::VertexSdkError,
    types::{AdminToken, User},
    vertex::Vertex,
};
use tokio;
use tracing::info;

/// Demonstrates the complete lifecycle of cluster setup and configuration management.
///
/// This example shows:
/// 1. Creating and configuring vertices
/// 2. Setting up a new cluster with the vertices
/// 3. Performing cluster health verification
/// 4. Exporting cluster configuration
/// 5. Creating a new cluster instance from exported configuration
///
/// # Errors
///
/// Returns a `VertexSdkError` if:
/// - Vertex initialization fails
/// - Cluster setup operations fail
/// - Health checks fail
/// - Configuration export/import operations fail
#[allow(unused)]
#[tokio::main]
async fn main() -> Result<(), VertexSdkError> {
    // Initialize logging for console output
    let _ = tracing_subscriber::fmt::try_init();
    info!("Starting cluster setup demonstration");

    // Define cluster parameters
    // These values should be replaced with actual addresses and tokens
    // provided by the Sodot team or your own configuration
    let admin_token = "secret".to_string();
    let addresses = [
        "http://127.0.0.1:3000".to_string(),
        "http://127.0.0.1:3001".to_string(),
        "http://127.0.0.1:3002".to_string(),
    ];
    let cluster_name = "sodot-cluster".to_string();
    info!(
        "Initialized cluster parameters with {} vertices",
        addresses.len()
    );

    // Initialize vertices
    let admin_token = AdminToken::new(admin_token).map_err(|_| {
        VertexSdkError::InvalidConfiguration("Failed to create admin token".to_string())
    })?;

    let vertices = addresses.map(|address| {
        Vertex::new(
            address.clone().parse().unwrap(),
            Some(User::Admin(admin_token.clone())),
        )
        .unwrap()
    });
    info!("Successfully created vertex instances");

    // Set up cluster with initialized vertices
    let cluster = Cluster::setup_cluster(vertices, cluster_name.clone().into()).await?;
    info!("Cluster setup completed successfully");

    // Verify cluster health
    cluster.health_check().await.map_err(|e| {
        info!("Initial cluster health check failed: {:?}", e);
        e
    })?;
    info!("Initial cluster health check passed");

    // Export cluster configuration
    let cluster_config = cluster.export_cluster_config().await?;
    info!("Successfully exported cluster configuration");

    // Demonstrate configuration reuse by creating new cluster instance
    let new_cluster = Cluster::new_from_config(cluster_config)?;
    info!("Created new cluster instance from exported configuration");

    // Verify new cluster health
    new_cluster.health_check().await.map_err(|e| {
        info!("New cluster health check failed: {:?}", e);
        e
    })?;
    info!("New cluster health check passed");

    info!("Cluster setup and configuration demonstration completed successfully");
    Ok(())
}
