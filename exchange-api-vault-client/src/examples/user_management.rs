//! # User Management and Role-Based Access Control Example
//!
//! This example demonstrates comprehensive user management and RBAC within a cluster,
//! including:
//!
//! - Creating users with specific system roles
//! - Understanding role capabilities and permissions
//! - Managing user access levels
//!
//! ## Available System Roles
//!
//! The system supports the following roles with distinct permissions:
//!
//! - `SystemAdmin`: Full system access and cluster management
//! - `PoliciesManager`: Policy and rule management
//! - `ResourceViewer`: Read-only access to system resources
//! - `CryptoUser`: Cryptographic operation privileges
//! - `KeysManager`: Complete key lifecycle management
//! - `KeysImporter`: Key import capabilities
//! - `KeysExporter`: Key export capabilities
//!
//! More about the RBAC can be found in the [Vertex documentation](https://docs.sodot.dev/vertex/users_and_access_control).
//!

use crate::{
    cluster::Cluster,
    errors::VertexSdkError,
    examples::get_configured_cluster,
    types::{ResourceName, SystemRole},
};
use tokio;
use tracing::info;

/// Demonstrates user management and role-based access control within a cluster.
///
/// This example covers:
/// 1. Cluster initialization
/// 2. Creating users with specific roles
/// 3. Understanding role capabilities
/// 4. Managing user permissions
///
/// # Errors
///
/// Returns a `VertexSdkError` if:
/// - Cluster initialization fails
/// - User creation fails
/// - Role assignment fails
/// - Permission verification fails
#[allow(unused)]
#[tokio::main]
async fn main() -> Result<(), VertexSdkError> {
    // Initialize logging for console output
    let _ = tracing_subscriber::fmt::try_init();
    info!("Starting user management demonstration");

    // Set up cluster
    let cluster_config = get_configured_cluster().await?;
    let mut cluster = Cluster::new_from_config(cluster_config)?;

    // Create cryptographic operations user
    let crypto_user: ResourceName = "crypto_user".into();
    let crypto_user_roles = vec![SystemRole::CryptoUser];
    cluster
        .create_user(Some(crypto_user.clone()), Some(crypto_user_roles.clone()))
        .await?;
    info!(
        "Created crypto operations user '{}' with permissions:",
        crypto_user.as_str()
    );
    info!("- Sign messages");
    info!("- Derive public keys");
    info!("- Perform cryptographic operations");

    // Create key import user
    let keys_importer: ResourceName = "keys_importer".to_string().into();
    let keys_importer_roles = vec![SystemRole::KeysImporter];
    cluster
        .create_user(
            Some(keys_importer.clone()),
            Some(keys_importer_roles.clone()),
        )
        .await?;
    info!(
        "Created key management user '{}' with permissions:",
        keys_importer.as_str()
    );
    info!("- Import cryptographic keys");
    info!("- View imported keys");

    info!("User management demonstration completed successfully");
    info!("Summary of created users and roles:");
    info!("1. {}: {:?}", crypto_user, crypto_user_roles);
    info!("2. {}: {:?}", keys_importer, keys_importer_roles);

    Ok(())
}
