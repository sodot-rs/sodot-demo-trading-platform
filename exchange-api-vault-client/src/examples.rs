//! # SDK Usage Examples
//!
//! This module contains documented examples and utility functions for demonstrating
//! common use cases of the example Vertex client.
//!
//! ## Example Modules
//!
//! - [`cluster_setup`] - Cluster initialization and configuration
//! - [`health_checks`] - System health monitoring
//! - [`message_signing`] - Cryptographic signing capabilities
//! - [`user_management`] - User and permission management
//!
//! ## Shared Utilities
//!
//! The following utility functions are used across the examples:
//!
//! - [`get_configured_cluster`] - Creates a pre-configured test cluster
//!
//! These utilities help demonstrate common patterns and reduce code duplication
//! in the example implementations.

use tracing::info;

use crate::{
    cluster::Cluster,
    errors::VertexSdkError,
    types::{AdminToken, ClusterConfig, User},
    vertex::Vertex,
};

// Example modules
pub mod cluster_setup;
pub mod health_checks;
pub mod message_signing;
pub mod user_management;

/// Creates and returns a configured test cluster.
///
/// This utility function sets up a basic cluster configuration using the hosted demo vertices.
///
/// # Returns
///
/// Returns a `ClusterConfig` that can be used to initialize a working cluster
/// for example purposes.
///
/// # Errors
///
/// Returns a `VertexSdkError` if:
/// - Vertex initialization fails
/// - Cluster setup fails
/// - Health check fails
/// - Configuration export fails
pub async fn get_configured_cluster() -> Result<ClusterConfig, VertexSdkError> {
    // Mock values for demonstration
    // You may want to replace these with the values provided by the Sodot team
    let admin_token = "secret".to_string();
    let addresses = [
        "http://127.0.0.1:3000".to_string(),
        "http://127.0.0.1:3001".to_string(),
        "http://127.0.0.1:3002".to_string(),
    ];

    let cluster_name = "sodot-cluster".to_string();

    let admin_token = AdminToken::new(admin_token.clone()).map_err(|_| {
        VertexSdkError::InvalidConfiguration("Failed to create admin token".to_string())
    })?;
    // Create vertices from the provided addresses
    let vertices = addresses.map(|address| {
        Vertex::new(
            address.clone().parse().unwrap(),
            Some(User::Admin(admin_token.clone())),
        )
        .unwrap()
    });

    // Setup the cluster with the created vertices and admin token
    let cluster = Cluster::setup_cluster(vertices, cluster_name.clone().into()).await?;

    // Perform a health check to ensure the cluster is functioning properly after setup
    match cluster.health_check().await {
        Ok(_) => info!("Cluster health check passed."),
        Err(e) => {
            info!("Cluster health check failed: {:?}", e);
            return Err(e);
        }
    }

    // Export the current cluster configuration
    // You can also save this configuration to a file or use it in other ways
    cluster.export_cluster_config().await
}
