//! # Vertex API Client
//!
//! This module provides a client for interacting with the Vertex API.
//! Full Vertex API reference can be found at: https://docs.sodot.dev/vertex/api-ref/sodot-vertex-api
//!
//! ### Disclaimer
//! This code is for demo purposes only and should not be used in production without proper testing and validation.
//! The API endpoints and request/response structures may be partial and not fully reflect the actual API as we only implemented the functionallity we needed for the demo backend.
//!

use crate::api_client::models::KeygenResponse;
use crate::errors::VertexSdkError;
use crate::types::{
    APIKey, AlgorithmTypes, KeyIdent, KeygenId, Message, ResourceName, SystemRole, UUID,
};
use anyhow::Result;
use http::uri::Authority;
use models::{
    AttachPolicyToKeyRequest, CreateClusterRequest, CreateRoomRequest, CreateRoomResponse,
    CreateUserWithCustomRolesRequest, CreateUserWithCustomRolesResponse, Ed25519SignRequest,
    GetPersistentKeygenIdResponse, HmacImportKeyRequest, HmacSignRequest, InsertVertexRequest,
    KeygenRequest, ListClustersResponse, ListVerticesResponse, SignRequest, SignResponse,
};
use reqwest::{
    header::{HeaderMap, HeaderValue},
    Client, Method,
};
use serde::{de::DeserializeOwned, Serialize};
use std::any::TypeId;
use std::num::NonZeroU16;
use std::{
    fmt::{Debug, Display},
    str,
};
use tracing::debug;
use url::Url;
use uuid::Uuid;

mod models;

const DEFAULT_VERTEX_SCHEME: &str = "https";

#[derive(Debug, Clone)]
pub struct VertexApiClient {
    http_client: Client,
    base_url: Url,
    api_key: Option<String>,
}

pub type SignerType = AlgorithmTypes;

impl SignerType {
    fn endpoint_path(&self) -> &'static str {
        match self {
            Self::HmacSha256 => "/hmac-sha256/sign",
            Self::Ed25519 => "/ed25519/sign",
        }
    }

    fn algorithm_name(&self) -> &'static str {
        match self {
            Self::HmacSha256 => "HMAC-SHA256",
            Self::Ed25519 => "Ed25519",
        }
    }
}

impl VertexApiClient {
    pub fn new(base_url: impl Display) -> Result<Self, VertexSdkError> {
        let base_url_str = base_url.to_string();
        let parsed_url = match Url::parse(&base_url_str) {
            Ok(url) if !url.scheme().is_empty() => url,
            _ => Url::parse(&format!("{DEFAULT_VERTEX_SCHEME}://{base_url_str}"))?,
        };

        let _ = Authority::try_from(parsed_url.host_str().unwrap_or(""))
            .map_err(|e| VertexSdkError::InvalidHostAddressError(e, base_url_str))?;

        Ok(VertexApiClient {
            http_client: Client::new(),
            base_url: parsed_url,
            api_key: None,
        })
    }

    pub fn with_api_key(mut self, api_key: String) -> Self {
        self.api_key = Some(api_key);
        self
    }

    fn auth_headers(&self) -> Result<HeaderMap, VertexSdkError> {
        let mut headers = HeaderMap::new();
        if let Some(api_key) = &self.api_key {
            headers.insert(
                "AUTHORIZATION",
                HeaderValue::from_str(api_key)
                    .map_err(|e| VertexSdkError::InvalidHeaderValue(e.to_string()))?,
            );
        }
        Ok(headers)
    }

    async fn request<T: Serialize + ?Sized, U: DeserializeOwned + 'static + Debug>(
        &self,
        method: Method,
        endpoint: &str,
        body: Option<&T>,
    ) -> Result<Option<U>, VertexSdkError> {
        let url = self.base_url.join(endpoint)?;

        let mut request = self.http_client.request(method, url.clone());
        if let Some(body) = body {
            request = request.json(body);
        }
        request = request.headers(self.auth_headers()?);

        debug!("Sending request: {request:?}");
        let response = request.send().await.map_err(|e| {
            VertexSdkError::ApiRequestFailed(format!(
                "Request failed | url: {} | error: {}",
                url, e
            ))
        })?;

        if !response.status().is_success() {
            let status_code = response.status().as_u16();
            return Err(VertexSdkError::ApiServerError {
                status_code,
                message: format!("Request failed with status: {status_code} | url: {url} | response text: {error_text}", 
                error_text = response.text().await.unwrap_or_default()),
            });
        }

        let bytes = response.bytes().await.map_err(|e| {
            VertexSdkError::ApiRequestFailed(format!(
                "Failed to read response body | url: {} | error: {}",
                url, e
            ))
        })?;

        if bytes.is_empty() || (TypeId::of::<U>() == TypeId::of::<()>()) {
            return Ok(None);
        }

        Ok(Some(serde_json::from_slice(&bytes).map_err(|e| {
            VertexSdkError::ApiResponseParseError(format!(
                "Failed to parse response | url: {} | error: {}",
                url, e
            ))
        })?))
    }

    pub async fn get<U: DeserializeOwned + 'static + Debug>(
        &self,
        endpoint: &str,
    ) -> Result<Option<U>, VertexSdkError> {
        self.request::<(), U>(Method::GET, endpoint, None).await
    }

    pub async fn post<T: Serialize + ?Sized, U: DeserializeOwned + 'static + Debug>(
        &self,
        endpoint: &str,
        body: &T,
    ) -> Result<Option<U>, VertexSdkError> {
        self.request(Method::POST, endpoint, Some(body)).await
    }

    // Health check endpoint
    #[tracing::instrument(skip(self), err)]
    pub async fn health_check(&self) -> Result<(), VertexSdkError> {
        let endpoint_path = "/health";
        self.get::<()>(endpoint_path).await?;

        Ok(())
    }

    // Room creation
    #[tracing::instrument(skip(self), err)]
    pub async fn create_room(&self, room_size: NonZeroU16) -> Result<UUID, VertexSdkError> {
        debug!("Creating a room with '{}' parties", room_size);

        let response: CreateRoomResponse = self
            .post("/create-room", &CreateRoomRequest { room_size })
            .await?
            .ok_or(VertexSdkError::ApiResponseParseError(
                "Room creation response is empty with status code 200 which shouldn't happen"
                    .to_string(),
            ))?;

        Ok(response.room_uuid)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn sign_message(
        &self,
        signer_type: SignerType,
        key_ident: KeyIdent,
        message: Message,
        room_uuid: UUID,
    ) -> Result<Vec<u8>, VertexSdkError> {
        let endpoint_path = signer_type.endpoint_path();
        let response: SignResponse = match signer_type {
            SignerType::HmacSha256 => {
                let request = HmacSignRequest::new(key_ident, room_uuid, message);
                self.post(endpoint_path, &request).await?
            }
            SignerType::Ed25519 => {
                let request = Ed25519SignRequest::new(key_ident, room_uuid, message);
                self.post(endpoint_path, &request).await?
            }
        }
        .ok_or(VertexSdkError::ApiResponseParseError(format!(
            "{} signing response is empty with status code 200 which shouldn't happen",
            signer_type.algorithm_name()
        )))?;

        Ok(response.signature)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn hmac_import_secret_share(
        &self,
        cluster_name: ResourceName,
        key_name: ResourceName,
        hmac_secret_share: String,
    ) -> Result<(), VertexSdkError> {
        let endpoint_path = "/cluster/hmac-sha256/import-secret-share";

        self.post::<_, ()>(
            endpoint_path,
            &HmacImportKeyRequest {
                key_name,
                cluster_name,
                hmac_secret_share,
            },
        )
        .await?;
        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn ed25519_keygen(
        &self,
        room_uuid: UUID,
        num_parties: NonZeroU16,
        threshold: NonZeroU16,
        cluster_name: ResourceName,
        key_name: ResourceName,
    ) -> Result<KeygenId, VertexSdkError> {
        let response: KeygenResponse = self
            .post(
                "/cluster/ed25519/keygen",
                &KeygenRequest {
                    room_uuid,
                    key_name,
                    num_parties,
                    threshold,
                    cluster_name,
                },
            )
            .await?
            .ok_or(VertexSdkError::ApiResponseParseError(
                "Ed25519 keygen response is empty".to_string(),
            ))?;
        println!("Response: {:?}", response);
        if let Some(key_id) = response.key_id {
            Ok(KeygenId::from(key_id))
        } else {
            Err(VertexSdkError::ApiResponseParseError(
                "Keygen response does not contain key_id".to_string(),
            ))
        }
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn ed25519_derive_pubkey(
        &self,
        key_name: ResourceName,
        derivation_path: Vec<u32>,
    ) -> Result<String, VertexSdkError> {
        let response: serde_json::Value = self
            .post(
                "/ed25519/derive-pubkey",
                &models::DerivePubkeyRequest {
                    key_name,
                    derivation_path,
                },
            )
            .await?
            .ok_or(VertexSdkError::ApiResponseParseError(
                "Ed25519 derive pubkey response is empty".to_string(),
            ))?;

        response["pubkey"]
            .as_str()
            .ok_or(VertexSdkError::ApiResponseParseError(
                "Missing pubkey field in response".to_string(),
            ))
            .map(|s| s.to_string())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn create_cluster(
        &self,
        name: ResourceName,
        vertices_domains: Vec<String>,
    ) -> Result<(), VertexSdkError> {
        let endpoint_path = "/admin/cluster/create-cluster";

        self.post::<_, ()>(
            endpoint_path,
            &CreateClusterRequest {
                name,
                vertices_domains,
            },
        )
        .await?;
        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn create_user_custom_roles(
        &self,
        name: Option<ResourceName>,
        roles: Vec<SystemRole>,
    ) -> Result<(Uuid, APIKey), VertexSdkError> {
        let endpoint_path = "/admin/create-user-with-custom-roles";

        let response: CreateUserWithCustomRolesResponse = self
            .post(
                endpoint_path,
                &CreateUserWithCustomRolesRequest { name, roles },
            )
            .await?
            .ok_or(VertexSdkError::ApiResponseParseError(
                "Create user response is empty with status code 200 which shouldn't happen"
                    .to_string(),
            ))?;

        Ok((response.user_id, response.api_key))
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn insert_vertex(
        &self,
        domain: String,
        persistent_keygen_id: String,
    ) -> Result<(), VertexSdkError> {
        let endpoint_path = "/admin/cluster/insert-vertex";

        self.post::<_, ()>(
            endpoint_path,
            &InsertVertexRequest {
                domain,
                persistent_keygen_id,
            },
        )
        .await
        .map_err(|e| match e {
            VertexSdkError::ApiServerError { message, .. }
                if message.contains(r#""err_type":"vertex_already_exists""#) =>
            {
                tracing::warn!("Vertex already exists in the cluster");
                VertexSdkError::VertexAlreadyInserted
            }
            _ => e,
        })?;

        Ok(())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn get_persistent_keygen_id(&self) -> Result<String, VertexSdkError> {
        let endpoint_path = "/cluster/persistent-keygen-id";

        let response: GetPersistentKeygenIdResponse  =
            self.get(endpoint_path).await?.ok_or(VertexSdkError::ApiResponseParseError(
                "Get persistent keygen ID response is empty with status code 200 which shouldn't happen"
                    .to_string(),
            ))?;

        Ok(response.keygen_id)
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn list_vertices(&self) -> Result<Vec<String>, VertexSdkError> {
        let response: ListVerticesResponse = self
            .get("/admin/cluster/list-vertices")
            .await?
            .ok_or(VertexSdkError::ApiResponseParseError(
                "List vertices response is empty with status code 200 which shouldn't happen"
                    .to_string(),
            ))?;

        Ok(response
            .vertices
            .into_iter()
            .map(|vertex| vertex.domain)
            .collect::<Vec<String>>())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn list_clusters(&self) -> Result<Vec<String>, VertexSdkError> {
        let response: ListClustersResponse = self
            .get("/admin/cluster/list-clusters")
            .await?
            .ok_or(VertexSdkError::ApiResponseParseError(
                "List clusters response is empty with status code 200 which shouldn't happen"
                    .to_string(),
            ))?;

        Ok(response
            .clusters
            .into_iter()
            .map(|cluster| cluster.name)
            .collect::<Vec<String>>())
    }

    #[tracing::instrument(skip(self), err)]
    pub async fn attach_policy_to_key(
        &self,
        policy_name: ResourceName,
        key_ident: KeyIdent,
    ) -> Result<(), VertexSdkError> {
        let endpoint_path = "/admin/policies/attach-policy-to-key";

        self.post::<_, ()>(
            endpoint_path,
            &AttachPolicyToKeyRequest {
                key_ident,
                policy_name,
            },
        )
        .await?;

        Ok(())
    }
}
