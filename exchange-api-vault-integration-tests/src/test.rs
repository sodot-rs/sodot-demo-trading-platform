#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use exchange_api_vault_client::{
        cluster::Cluster,
        types::{
            AdminToken, AlgorithmTypes, ClusterUserConfig, HostAddress, Message, SystemRole, User,
        },
        vertex::Vertex,
    };
    use tracing::info;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_cluster_operations() -> Result<(), anyhow::Error> {
        let _ = tracing_subscriber::fmt::try_init();

        info!("Starting the integration test");

        let admin_token = "super_user";
        let username = Uuid::new_v4().to_string();
        let cluster_name = Uuid::new_v4().to_string();

        info!("Creating vertices");
        let addresses = ["localhost:9001", "localhost:9002", "localhost:9003"]
            .map(|host| HostAddress::from_str(host).unwrap());

        info!("Initializing {} Vertex nodes", addresses.len());

        let admin_token = AdminToken::new(admin_token.to_string()).map_err(|_| {
            exchange_api_vault_client::errors::VertexSdkError::InvalidConfiguration(
                "Failed to create admin token".to_string(),
            )
        })?;

        let vertices = addresses.map(|address| {
            Vertex::new(address.clone(), Some(User::Admin(admin_token.clone())))
                .expect("Failed to create Vertex instance")
        });

        let mut cluster = Cluster::setup_cluster(vertices, cluster_name.to_string().into()).await?;

        assert!(
            cluster.health_check().await.is_ok(),
            "Health check on the initial cluster should succeed."
        );

        let roles = vec![
            SystemRole::CryptoUser,
            SystemRole::KeysManager,
            SystemRole::PoliciesManager,
        ];

        let host_user_map: ClusterUserConfig = cluster
            .create_user(Some(username.into()), Some(roles))
            .await?;

        let cluster_config = cluster.export_cluster_config().await?;

        info!("Creating new cluster with admin user");
        let cluster_with_admin_user = Cluster::new_from_config(cluster_config)?;

        assert!(
            cluster_with_admin_user.health_check().await.is_ok(),
            "Health check on new created user cluster should succeed."
        );

        info!("Assigning user to the cluster");
        cluster.set_active_user(host_user_map.clone()).await?;

        let cluster_config = cluster.export_cluster_config().await?;

        info!("Creating new cluster with user token");
        let cluster_user = Cluster::new_from_config(cluster_config)?;

        assert!(
            cluster_user.health_check().await.is_ok(),
            "Health check on new created user cluster should succeed."
        );

        info!("Importing full hmac key");

        // Import secret shares
        let splitted_key = [
            "0076691cffdf927a3fccf6ba365e6f4675efcdc7969059120f9cfa7e1709b75d90d79f377661971e6f4162d07138ffc37e4462b041b348b38b7b65535406aaaf850072afe70e09f39b2a83240999f1f999e4072eb0172fbe9e21f275b276a01589dab054af6180e4d2866d44dd6b471d654263428bd66d42880dfd157efb00a31f0100",
            "0076691cffdf927a3fccf6ba365e6f4675efcdc7969059120f9cfa7e1709b75d90ed3fc1f203f406afe21ee4723da10e5d529834a4fc357de34cc6b0d34e9983e80a6367688806ecc9b734445c2f0713e465636b27420c8f3a8440f884aa446492b1eedd42937c837bd375407ad908da01e3dea0c0d1d79ebbd4436aa4f9b184e50200",
            "0076691cffdf927a3fccf6ba365e6f4675efcdc7969059120f9cfa7e1709b75d90ea73c5438be510db92253482411ec3a231faad49db1c03dabe1e0e7d1977ebe0613dee857afa8b60e22c40fb9d48d480c4de896c45b653095dfe875ea8f54368d0a19c20e78ffb801bda2488ddb1f718c307071c834e732ca84f984827e4d2040300"
        ].map(String::from);
        // Choose a random key name
        let key_name = Uuid::new_v4().to_string();
        let cluster_key = cluster
            .import_hmac_key_shares(key_name.clone().into(), splitted_key)
            .await?
            .with_algorithm(AlgorithmTypes::HmacSha256);

        info!("Generating Ed25519 key with name: {}", key_name.clone());

        let key_name = Uuid::new_v4().to_string();
        let (pubkey_pem, _) = cluster
            .generate_ed25519_key(key_name.clone().into())
            .await?;

        assert!(!pubkey_pem.is_empty(), "Public key should not be empty");
        assert!(
            pubkey_pem.contains("BEGIN PUBLIC KEY"),
            "PEM format should be correct"
        );

        let message = "message";

        info!("Signing hmac with key name");
        let signature = cluster.sign(&cluster_key, Message::from(message)).await?;

        assert!(!signature.is_empty(), "The signature must not be empty.");
        assert_eq!(
            signature.len(),
            32,
            "The signature must be exactly 64 bytes long."
        );

        let message = "test message for ed25519 signing";
        let msg = Message::from(message);

        info!("Signing message with Ed25519 key");
        let cluster_key = cluster
            .create_key_mapping(key_name.into())?
            .with_algorithm(AlgorithmTypes::Ed25519);
        let signature = cluster.sign(&cluster_key, msg).await?;

        assert!(
            !signature.is_empty(),
            "Ed25519 signature should not be empty"
        );

        let policy_name = "limit-half-btc-orders";

        cluster
            .attach_policy_to_cluster_key(policy_name.into(), &cluster_key)
            .await?;

        info!("The test passed successfully.");
        Ok(())
    }
}
