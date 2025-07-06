//! # Cluster Management
//!
//! This module demonstrates how to manage and interact with a cluster of vertex instances.
//!
//! ## It Covers:
//!
//! - Cluster Creation And Configuration
//! - Distributed Key Operations
//! - User Access Control
//! - Health Monitoring
//! - Exporting / Importing Key Shares
//!

use futures_util::future::try_join_all;
use std::{collections::HashMap, num::NonZeroU16};
use tracing::info;

use crate::{
    errors::VertexSdkError,
    types::{
        ClusterConfig, ClusterKey, ClusterUserConfig, HostAddress, KeyIdent, KeygenId, Message,
        PemPublicKey, ResourceName, SystemRole, User, UUID,
    },
    vertex::Vertex,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};

const CLUSTER_SIZE: u16 = 3;

/// Represents a cluster of vertex nodes.
#[derive(Clone)]
pub struct Cluster {
    /// Collection of managed vertex nodes
    vertices: [Vertex; 3],
    /// Unique identifier for the cluster
    cluster_name: ResourceName,
}

impl Cluster {
    fn new(vertices: [Vertex; 3], cluster_name: ResourceName) -> Result<Self, VertexSdkError> {
        Ok(Self {
            vertices,
            cluster_name,
        })
    }

    pub fn new_from_config(cluster_config: ClusterConfig) -> Result<Self, VertexSdkError> {
        let cluster_name = cluster_config.cluster_name.clone();
        let vertices = cluster_config
            .vertices_mapper
            .into_iter()
            .map(|(hostname, user)| Vertex::new(hostname.clone(), Some(user)))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|vec: Vec<Vertex>| {
                VertexSdkError::InvalidConfiguration(format!(
                    "Expected number of vertices in configuration is {} but shouold be exactly 3",
                    vec.len()
                ))
            })?;

        Ok(Self {
            vertices,
            cluster_name,
        })
    }

    pub async fn setup_cluster(
        vertices: [Vertex; 3],
        cluster_name: ResourceName,
    ) -> Result<Cluster, VertexSdkError> {
        info!("Setting up cluster with vertices: {:?}", vertices);
        let cluster = Cluster::new(vertices, cluster_name)?;

        cluster.insert_vertices_into_cluster().await?;
        cluster.create_cluster().await?;

        Ok(cluster)
    }

    async fn insert_vertices_into_cluster(&self) -> Result<(), VertexSdkError> {
        info!("Inserting vertices into the cluster");

        let vertices_domains: Vec<(HostAddress, KeygenId)> =
            try_join_all(self.vertices.iter().map(|vertex| async {
                let persistent_keygen_id = vertex.get_persistent_keygen_id().await?;
                Ok::<(HostAddress, KeygenId), VertexSdkError>((
                    vertex.hostname.clone(),
                    persistent_keygen_id,
                ))
            }))
            .await?;

        try_join_all(self.vertices.iter().map(|vertex| {
            let other_vertices_domains: Vec<(HostAddress, KeygenId)> = vertices_domains
                .iter()
                .filter(|(domain, _)| *domain != vertex.hostname)
                .cloned()
                .collect();

            vertex.insert_vertices(other_vertices_domains)
        }))
        .await?;

        Ok(())
    }

    async fn create_cluster(&self) -> Result<(), VertexSdkError> {
        info!("Creating cluster");

        let vertices_domains: Vec<HostAddress> = self
            .vertices
            .iter()
            .map(|vertex| vertex.hostname.clone())
            .collect();
        try_join_all(self.vertices.iter().map(|vertex| {
            let other_vertices_domains = vertices_domains
                .iter()
                .filter(|domain| **domain != vertex.hostname)
                .cloned()
                .collect();
            vertex.create_cluster(other_vertices_domains, self.cluster_name.clone())
        }))
        .await?;
        Ok(())
    }

    pub async fn health_check(&self) -> Result<(), VertexSdkError> {
        try_join_all(self.vertices.iter().map(|vertex| vertex.health_check()))
            .await
            .map_err(|_| VertexSdkError::VertexHealthCheckFailed)?;
        Ok(())
    }

    pub async fn export_cluster_config(&self) -> Result<ClusterConfig, VertexSdkError> {
        let vertex_details = self
            .vertices
            .iter()
            .map(|vertex| {
                let user = vertex.get_active_user()?;
                Ok((vertex.hostname.clone(), user))
            })
            .collect::<Result<HashMap<_, _>, VertexSdkError>>()?;

        let vertices_mapper = vertex_details.into();
        let cluster_name = self.cluster_name.clone();

        Ok(ClusterConfig {
            vertices_mapper,
            cluster_name,
        })
    }

    pub async fn set_active_user(
        &mut self,
        host_user_map: ClusterUserConfig,
    ) -> Result<(), VertexSdkError> {
        try_join_all(self.vertices.iter_mut().map(|vertex| async {
            vertex.assign_user(host_user_map.get(&vertex.hostname)?.clone())
        }))
        .await?;

        Ok(())
    }

    pub async fn generate_ed25519_key(
        &self,
        key_name: ResourceName,
    ) -> Result<(PemPublicKey, KeygenId), VertexSdkError> {
        let room_uuid = self._create_room(CLUSTER_SIZE.try_into().unwrap()).await?;

        let num_parties = CLUSTER_SIZE.try_into().unwrap();
        let threshold: NonZeroU16 = 2u16.try_into().unwrap();

        let keygen_ids = try_join_all(self.vertices.iter().map(|vertex| {
            let key_name = key_name.clone();
            let cluster_name = self.cluster_name.clone();

            async move {
                vertex
                    .keygen(key_name, num_parties, threshold, cluster_name, room_uuid)
                    .await
            }
        }))
        .await?;

        let pubkey = self.get_ed25519_pubkey(&key_name).await?;

        Ok((pubkey, keygen_ids[0].clone()))
    }

    fn pubkey_to_pem(&self, pubkey_hex: &str) -> Result<String, VertexSdkError> {
        let pubkey_bytes = hex::decode(pubkey_hex)
            .map_err(|e| VertexSdkError::InvalidInput(format!("Invalid pubkey hex: {}", e)))?;

        let prefix: [u8; 12] = [
            0x30, 0x2A, 0x30, 0x05, 0x06, 0x03, 0x2B, 0x65, 0x70, 0x03, 0x21, 0x00,
        ];

        let mut der_bytes = Vec::with_capacity(prefix.len() + pubkey_bytes.len());
        der_bytes.extend_from_slice(&prefix);
        der_bytes.extend_from_slice(&pubkey_bytes);

        let b64 = STANDARD.encode(&der_bytes);
        let pem = format!(
            "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----",
            b64.chars()
                .collect::<Vec<_>>()
                .chunks(64)
                .map(|c| c.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(pem)
    }

    pub async fn get_ed25519_pubkey(
        &self,
        key_name: &ResourceName,
    ) -> Result<String, VertexSdkError> {
        let derivation_path = Vec::<u32>::new();

        let pubkey = self.vertices[0]
            .derive_pubkey(key_name.clone(), derivation_path)
            .await?;

        let pem = self.pubkey_to_pem(&pubkey)?;

        Ok(pem)
    }

    pub async fn create_user(
        &mut self,
        user_name: Option<ResourceName>,
        roles: Option<Vec<SystemRole>>,
    ) -> Result<ClusterUserConfig, VertexSdkError> {
        let user_creation_results: Vec<(HostAddress, User)> =
            try_join_all(self.vertices.iter_mut().map(|vertex| {
                let roles = roles
                    .clone()
                    .unwrap_or(vec![SystemRole::CryptoUser, SystemRole::KeysManager]); // default roles for a new user
                let user_name = user_name.clone();

                async move {
                    let user = vertex.create_user(user_name, roles).await?;
                    Ok::<(HostAddress, User), VertexSdkError>((vertex.hostname.clone(), user))
                }
            }))
            .await?;

        let host_user_map: ClusterUserConfig = HashMap::from_iter(user_creation_results).into();

        Ok(host_user_map)
    }

    async fn _create_room(&self, room_size: NonZeroU16) -> Result<UUID, VertexSdkError> {
        // It doesn't matter which vertex we use to create the room
        self.vertices[0].create_room(room_size).await
    }

    pub async fn import_hmac_key_shares(
        &self,
        key_name: ResourceName,
        hmac_secret_shares: [String; 3],
    ) -> Result<ClusterKey, VertexSdkError> {
        if hmac_secret_shares.len() != self.vertices.len() {
            return Err(VertexSdkError::InvalidInput(format!(
                "Number of shares ({}) must match number of vertices ({})",
                hmac_secret_shares.len(),
                self.vertices.len()
            )));
        }

        let vertex_to_key = try_join_all(
            self.vertices
                .iter()
                .zip(hmac_secret_shares.into_iter())
                .map(|(vertex, hmac_secret_share)| {
                    let key_name = key_name.clone();
                    let cluster_name = self.cluster_name.clone();

                    async move {
                        vertex
                            .import_secret_share(cluster_name, key_name.clone(), hmac_secret_share)
                            .await?;
                        Ok::<_, VertexSdkError>((
                            vertex.hostname.clone(),
                            KeyIdent::KeyName(key_name),
                        ))
                    }
                }),
        )
        .await?;

        Ok(HashMap::from_iter(vertex_to_key).into())
    }

    pub async fn sign(
        &self,
        cluster_key: &ClusterKey,
        msg: Message,
    ) -> Result<Vec<u8>, VertexSdkError> {
        let signer_type = cluster_key.get_algorithm();

        let room_uuid = self._create_room(CLUSTER_SIZE.try_into().unwrap()).await?;
        let mut signatures = try_join_all(self.vertices.iter().map(|vertex| async {
            let key_ident = cluster_key.get(&vertex.hostname)?;
            vertex
                .sign(signer_type, key_ident.clone(), msg.clone(), room_uuid)
                .await
        }))
        .await?;

        let res = signatures
            .pop()
            .expect("There's at least one vertex in the cluster");

        // Check if all signatures are the same
        // This check is necessary because the signing is distributed
        // and we need to ensure that all vertices agree on the same signature
        if signatures.iter().any(|r| &res != r) {
            return Err(VertexSdkError::SignatureMismatch);
        }

        Ok(res)
    }

    pub fn create_key_mapping(&self, key_name: ResourceName) -> Result<ClusterKey, VertexSdkError> {
        let vertex_to_key = self
            .vertices
            .iter()
            .map(|vertex| {
                Ok::<_, VertexSdkError>((
                    vertex.hostname.clone(),
                    KeyIdent::KeyName(key_name.clone()),
                ))
            })
            .collect::<Result<HashMap<_, _>, _>>()?;

        Ok(vertex_to_key.into())
    }

    pub async fn attach_policy_to_cluster_key(
        &self,
        policy_name: ResourceName,
        cluster_key: &ClusterKey,
    ) -> Result<(), VertexSdkError> {
        info!("Attaching policy to cluster key");

        try_join_all(self.vertices.iter().map(|vertex| {
            let policy_name = policy_name.clone();
            let key_ident = cluster_key.get(&vertex.hostname);

            async {
                vertex
                    .attach_policy_to_key(policy_name, key_ident?.clone())
                    .await
            }
        }))
        .await?;

        Ok(())
    }
}
