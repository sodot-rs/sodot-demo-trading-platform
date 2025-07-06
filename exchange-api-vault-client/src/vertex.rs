//! # Vertex Node Management
//!
//! This module provides functionality for managing individual vertex nodes within
//! the distributed system. A vertex represents a single node in the cluster,
//! handling network communication, authentication, and API operations.
//!
//! For more info about the Vertex, see the [Vertex Overview](https://docs.sodot.dev/vertex/overview).
//!
//! ## Core Features
//!
//! - Vertex creation and configuration
//! - Network communication management
//! - User authentication and authorization
//! - API client configuration
//! - Health monitoring

use futures_util::future::try_join_all;
use std::{fmt::Debug, num::NonZeroU16};
use tracing::info;

use crate::{
    api_client::{SignerType, VertexApiClient},
    errors::VertexSdkError,
    types::{HostAddress, KeyIdent, KeygenId, Message, ResourceName, SystemRole, User, UUID},
};

/// Represents a vertex node in the distributed system.
///
/// A vertex is a fundamental unit in the cluster architecture, representing
/// a single node with its network location, user assignment, and configuration.
/// Vertices form the backbone of the distributed system's topology.
///
/// # Fields
///
/// * `hostname` - Network address and connection details for the vertex
/// * `assigned_user` - Optional user assignment for access control
/// * `api_client` - API client for vertex communication
#[derive(Clone, Debug)]
pub struct Vertex {
    /// Network address of the vertex node
    pub hostname: HostAddress,
    /// User assigned to this vertex for authentication and authorization
    active_user: Option<User>,
    /// API client for communication with this vertex
    api_client: VertexApiClient,
}

impl Vertex {
    pub fn new(hostname: HostAddress, user: Option<User>) -> Result<Self, VertexSdkError> {
        let mut api_client = VertexApiClient::new(hostname.as_str())?;

        if let Some(user) = &user {
            api_client = api_client.with_api_key(user.retrieve_key()?);
        }

        Ok(Self {
            hostname,
            active_user: user,
            api_client,
        })
    }

    pub fn assign_user(&mut self, user: User) -> Result<(), VertexSdkError> {
        let api_client =
            VertexApiClient::new(self.hostname.clone())?.with_api_key(user.retrieve_key()?);

        self.active_user = Some(user);
        self.api_client = api_client;

        Ok(())
    }

    pub async fn get_persistent_keygen_id(&self) -> Result<String, VertexSdkError> {
        let keygen_id = self
            .api_client
            .get_persistent_keygen_id()
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))?;

        Ok(keygen_id)
    }

    pub async fn insert_vertices(
        &self,
        vertices_domains: Vec<(HostAddress, KeygenId)>,
    ) -> Result<(), VertexSdkError> {
        if self.active_user.is_none() {
            return Err(VertexSdkError::UserNotAssigned);
        }

        try_join_all(vertices_domains.into_iter().map(
            |(domain, persistent_keygen_id)| async move {
                let result = self
                    .api_client
                    .insert_vertex(domain.to_string(), persistent_keygen_id)
                    .await;

                match result {
                    Ok(_) => Ok(()),
                    Err(VertexSdkError::VertexAlreadyInserted) => {
                        // Vertex already inserted, no need to do anything
                        Ok(())
                    }
                    Err(e) => Err(VertexSdkError::ApiClientError(e.to_string())),
                }
            },
        ))
        .await?;

        Ok(())
    }

    pub async fn create_cluster(
        &self,
        vertices_domains: Vec<HostAddress>,
        cluster_name: ResourceName,
    ) -> Result<(), VertexSdkError> {
        if self.active_user.is_none() {
            return Err(VertexSdkError::UserNotAssigned);
        }

        info!("Creating cluster with vertices: {:?}", vertices_domains);
        let vertices_domains = vertices_domains.iter().map(|v| v.to_string()).collect();

        self.api_client
            .create_cluster(cluster_name, vertices_domains)
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))?;

        Ok(())
    }

    pub fn get_active_user(&self) -> Result<User, VertexSdkError> {
        self.active_user
            .clone()
            .ok_or(VertexSdkError::UserNotAssigned)
    }

    pub async fn health_check(&self) -> Result<(), VertexSdkError> {
        self.api_client
            .health_check()
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))
    }

    pub async fn create_user(
        &mut self,
        user_name: Option<ResourceName>,
        roles: Vec<SystemRole>,
    ) -> Result<User, VertexSdkError> {
        if self.active_user.is_none() {
            return Err(VertexSdkError::UserNotAssigned);
        }

        let (user_id, api_key) = self
            .api_client
            .create_user_custom_roles(user_name, roles.clone())
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))?;

        Ok(User::User { user_id, api_key })
    }

    pub async fn create_room(&self, room_size: NonZeroU16) -> Result<UUID, VertexSdkError> {
        let room_uuid = self
            .api_client
            .create_room(room_size)
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))?;

        Ok(room_uuid)
    }

    pub async fn import_secret_share(
        &self,
        cluster_name: ResourceName,
        key_name: ResourceName,
        hmac_secret_share: String,
    ) -> Result<(), VertexSdkError> {
        self.api_client
            .hmac_import_secret_share(cluster_name, key_name.clone(), hmac_secret_share)
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))?;

        Ok(())
    }

    pub async fn derive_pubkey(
        &self,
        key_name: ResourceName,
        derivation_path: Vec<u32>,
    ) -> Result<String, VertexSdkError> {
        self.api_client
            .ed25519_derive_pubkey(key_name, derivation_path)
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))
    }

    pub async fn keygen(
        &self,
        key_name: ResourceName,
        num_parties: NonZeroU16,
        threshold: NonZeroU16,
        cluster_name: ResourceName,
        room_uuid: UUID,
    ) -> Result<KeygenId, VertexSdkError> {
        if self.active_user.is_none() {
            return Err(VertexSdkError::UserNotAssigned);
        }

        self.api_client
            .ed25519_keygen(room_uuid, num_parties, threshold, cluster_name, key_name)
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))
    }

    pub async fn list_vertices(&self) -> Result<Vec<String>, VertexSdkError> {
        self.api_client.list_vertices().await
    }

    pub async fn list_clusters(&self) -> Result<Vec<String>, VertexSdkError> {
        self.api_client.list_clusters().await
    }

    pub async fn sign(
        &self,
        signer_type: SignerType,
        key_ident: KeyIdent,
        msg: Message,
        room_uuid: UUID,
    ) -> Result<Vec<u8>, VertexSdkError> {
        let signature = self
            .api_client
            .sign_message(signer_type, key_ident, msg, room_uuid)
            .await?;
        Ok(signature)
    }

    pub async fn hmac_sign(
        &self,
        key_ident: KeyIdent,
        msg: Message,
        room_uuid: UUID,
    ) -> Result<Vec<u8>, VertexSdkError> {
        self.sign(SignerType::HmacSha256, key_ident, msg, room_uuid)
            .await
    }

    pub async fn ed25519_sign(
        &self,
        key_ident: KeyIdent,
        msg: Message,
        room_uuid: UUID,
    ) -> Result<Vec<u8>, VertexSdkError> {
        self.sign(SignerType::Ed25519, key_ident, msg, room_uuid)
            .await
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn attach_policy_to_key(
        &self,
        policy_name: ResourceName,
        key_ident: KeyIdent,
    ) -> Result<(), VertexSdkError> {
        if self.active_user.is_none() {
            return Err(VertexSdkError::UserNotAssigned);
        }
        self.api_client
            .attach_policy_to_key(policy_name, key_ident)
            .await
            .map_err(|e| VertexSdkError::ApiClientError(e.to_string()))
    }
}
