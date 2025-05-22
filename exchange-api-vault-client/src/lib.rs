//! # Vertex SDK
//!
//! The Vertex SDK is a Rust library designed to demonstrate the capabilities of Sodot Vertex and its Cluster API
//!
//! This SDK provides robust functionality for:
//! - Cluster management and configuration
//! - Calling the API for distributed cryptographic operations and key management
//! - User access control and permission management
//! - Health monitoring and system verification
//!
//! # Examples
//!
//! See the [`examples`] module for detailed, documented examples:
//!
//! - [`examples::cluster_setup`] - Demonstrates initializing and configuring a cluster,
//!   including vertex setup and initial configuration.
//!
//! - [`examples::health_checks`] - Shows how to implement comprehensive health checks
//!   at various stages of cluster operations.
//!
//! - [`examples::user_management`] - Illustrates user creation, role assignment,
//!   and permission management within a cluster.
//!
//! - [`examples::import_api_key`] - Covers importing, managing, and working with
//!   cryptographic keys in the cluster.
//!
//! - [`examples::message_signing`] - Demonstrates message signing capabilities using
//!   cluster-managed keys.
//!
//! Run any example using:
//! ```bash
//! cargo run --example <example_name>
//! ```
//!
//! # Modules
//!
//! - [`cluster`]: Core cluster management functionality
//! - [`vertex`]: Vertex node configuration and management
//! - [`types`]: Common types and data structures
//! - [`errors`]: Error types and handling
//! - [`examples`]: Documented examples and use cases

pub mod api_client;
pub mod cluster;
pub mod errors;
pub mod examples;
pub mod types;
pub mod vertex;
