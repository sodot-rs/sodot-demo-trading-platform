//! # Cluster Health Monitoring Example
//!
//! This example demonstrates how to monitor and verify cluster health status,
//! including:
//!
//! - Initial health verification after cluster setup
//! - Health status monitoring at critical operational stages
//! - Proper error handling and health status reporting
//!
//! ## Health Check Process
//!
//! The health check verifies:
//! 1. Connectivity to all cluster vertices
//! 2. Proper configuration status
//! 3. System service availability
//!
//! Health checks should be performed regularly and after any significant
//! cluster operations to ensure system stability.

use crate::{cluster::Cluster, errors::VertexSdkError, examples::get_configured_cluster};
use tokio;
use tracing::info;

/// Demonstrates comprehensive cluster health monitoring capabilities.
///
/// This example shows:
/// 1. Cluster initialization and setup
/// 2. Initial health verification
/// 3. Health status monitoring
/// 4. Error handling and reporting
///
/// # Errors
///
/// Returns a `VertexSdkError` if:
/// - Cluster initialization fails
/// - Vertex setup fails
/// - Health check operations fail
/// - Configuration verification fails
#[allow(unused)]
#[tokio::main]
async fn main() -> Result<(), VertexSdkError> {
    // Initialize logging for console output
    let _ = tracing_subscriber::fmt::try_init();
    info!("Starting cluster health monitoring demonstration");

    let cluster = Cluster::new_from_config(get_configured_cluster().await?)?;
    info!("Cluster initialized successfully");

    // Perform initial health verification
    match cluster.health_check().await {
        Ok(_) => {
            info!("Initial cluster health check passed");
            info!("Status: All systems operational");
            info!("Verification: All vertices responding");
            info!("Configuration: Properly initialized");
        }
        Err(e) => {
            info!("Initial cluster health check failed");
            info!("Error details: {:?}", e);
            info!("Status: System requires attention");
            return Err(e);
        }
    }

    info!("Cluster health monitoring demonstration completed successfully");
    info!("Health Status Summary:");
    info!("- Cluster Configuration: Verified");
    info!("- Vertex Connectivity: Confirmed");
    info!("- System Services: Operational");

    Ok(())
}
