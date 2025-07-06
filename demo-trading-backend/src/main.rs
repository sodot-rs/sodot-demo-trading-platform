use std::{env, net::SocketAddr};

use anyhow::{Context, Result};
use axum::{
    http::Method,
    routing::{get, post},
    Router,
};

use dotenv::dotenv;
use exchange_api_vault_client::{
    cluster::Cluster,
    types::{AdminToken, ClusterUserConfig, HostAddress, SystemRole, User},
    vertex::Vertex,
};
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tracing::info;
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

mod handlers;
mod models;

// This example demonstrates how to use the Vertex SDK to create an example trading backend server
// that interacts with the Vertex cluster and handles trading operations.
//
// The server provides endpoints for importing keys, checking balances, and executing buy/sell orders.

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(true)
        .init();

    info!("Starting the Sodot demo trading backend server!");

    // First, we need to set up the Vertex cluster.
    // The cluster is a collection of Vertex instances that work together to provide a secure and scalable environment for key management and trading operations.
    // In this example, we will create a cluster with three Vertex instances.
    //
    // The prerequisites for running this example are:
    // - 3 running Vertex instances
    // - A valid API key for each Vertex instance with admin privileges (here we use the VERTEX_ADMIN_TOKEN environment variable which is the same for all instances)

    let cluster_name = Uuid::new_v4().to_string(); // Generate a random cluster name
    let username = Uuid::new_v4().to_string(); // Generate a random username for the cluster user

    // Define the addresses of the Vertex instances in the cluster
    let vertices = get_vertices()?;
    info!("Successfully created Vertex instances");

    info!("Setting up a new Vertex Cluster '{}'", cluster_name);
    let mut vertex_cluster =
        Cluster::setup_cluster(vertices, cluster_name.to_string().into()).await?;
    info!("Cluster setup complete");

    // In reality, you'll only have to setup the cluster once and then you'll be able to use it.
    // Call vertex_cluster.export_cluster_config() to export the cluster config,
    // and then use it to create a new cluster with the same configuration with:
    // Cluster::new_from_config(cluster_config)

    let deserired_user_roles = vec![
        SystemRole::CryptoUser, // We need this role to be able to use the keys to sign trading requests
        SystemRole::KeysManager, // We need this role to be able to import the keys
        SystemRole::PoliciesManager, // We need this role to be able to set the policy for the keys
    ];

    // Create a new user in the cluster with the desired roles
    let cluster_user: ClusterUserConfig = vertex_cluster
        .create_user(Some(username.into()), Some(deserired_user_roles))
        .await?;

    vertex_cluster.set_active_user(cluster_user.clone()).await?;

    info!("Initializing application state");
    let app_state = handlers::init_app_state(vertex_cluster);

    info!("Configuring API routes");

    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST])
        .allow_origin(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/hmac/import_secret", post(handlers::handle_import_secret))
        .route("/balance", get(handlers::handle_show_balance))
        .route("/buy", post(handlers::handle_buy))
        .route("/sell", post(handlers::handle_sell))
        .route("/ed25519/generate_key", post(handlers::handle_generate_key))
        .route("/ws_login", post(handlers::handle_ws_login))
        .route("/ws_strategy", post(handlers::handle_ws_trading_strategy))
        .route("/ws_disconnect", post(handlers::handle_ws_disconnect))
        .route("/health", get(handlers::handle_health_check))
        .route(
            "/convert/:receive_currency",
            get(handlers::handle_convert_balance),
        )
        .layer(cors)
        .with_state(app_state);

    info!("Loading server port from environment");
    let listen_port = env::var("BE_LISTEN_PORT")
        .ok()
        .and_then(|port| port.parse::<u16>().ok())
        .unwrap_or(3000);

    let listen_address = SocketAddr::from(([0, 0, 0, 0], listen_port));
    info!("Starting HTTP server on {listen_address}");
    let listener = TcpListener::bind(listen_address)
        .await
        .context("Failed to bind to socket address")?;
    info!("HTTP server listening on {listen_address}. To contact: curl http://{listen_address}");

    info!("Starting server");
    axum::serve(listener, app)
        .await
        .context("Failed to start server")?;

    Ok(())
}

fn get_vertices() -> Result<[Vertex; 3]> {
    let vertex_addrs = (0..=2)
        .map(|i| {
            let vertex_addr = env::var(format!("VERTEX_ADDRESS_{i}"))
                .unwrap_or(format!("demo-exchange-vault-{i}.sodot.dev"));

            let vertex_api_key = env::var(format!("VERTEX_API_KEY_{i}"))
                .or(env::var("VERTEX_ADMIN_TOKEN"))
                .context(
                    "VERTEX_API_KEY_{i} nor VERTEX_ADMIN_TOKEN environment variables are not set",
                )?;

            let vertex_addr = vertex_addr
                .parse::<HostAddress>()
                .context(format!("Failed to parse Vertex address: {vertex_addr}"))?;

            let admin_token = AdminToken::new(vertex_api_key).context(format!(
                "Failed to create AdminToken for address: {vertex_addr}"
            ))?;
            let user = User::Admin(admin_token);

            Vertex::new(vertex_addr, Some(user)).context("Failed to create Vertex instance")
        })
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to parse Vertex addresses")?;

    let vertex_addrs: [Vertex; 3] = vertex_addrs
        .try_into()
        .expect("Expected exactly 3 Vertex addresses");

    Ok(vertex_addrs)
}
