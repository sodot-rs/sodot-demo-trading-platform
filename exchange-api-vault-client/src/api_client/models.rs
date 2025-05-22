use std::num::NonZeroU16;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::{APIKey, KeyIdent, Message, ResourceName, SystemRole, UUID};

#[derive(Serialize, Debug)]
pub(crate) struct CreateRoomRequest {
    pub(crate) room_size: NonZeroU16,
}

#[derive(Deserialize, Debug)]
pub(crate) struct CreateRoomResponse {
    pub(crate) room_uuid: UUID,
}

#[derive(Serialize, Debug)]
pub(crate) struct HmacSignMsgRequest {
    #[serde(flatten)]
    pub(crate) key_ident: KeyIdent,

    pub(crate) room_uuid: UUID,
    pub(crate) message: Message,
}

#[derive(Deserialize, Debug)]
pub(crate) struct HmacSignResponse {
    #[serde(with = "hex::serde")]
    pub(crate) signature: Vec<u8>,
}

#[derive(Serialize, Debug)]
pub(crate) struct HmacImportKeyRequest {
    pub(crate) key_name: ResourceName,
    pub(crate) cluster_name: ResourceName,
    pub(crate) hmac_secret_share: String,
}

#[derive(Serialize, Debug)]
pub(crate) struct CreateClusterRequest {
    pub(crate) name: ResourceName,
    pub(crate) vertices_domains: Vec<String>,
}

#[derive(Serialize, Debug)]
pub(crate) struct CreateUserWithCustomRolesRequest {
    pub(crate) roles: Vec<SystemRole>,
    pub(crate) name: Option<ResourceName>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct CreateUserWithCustomRolesResponse {
    pub(crate) user_id: Uuid,
    pub(crate) api_key: APIKey,
}

#[derive(Serialize, Debug)]
pub(crate) struct InsertVertexRequest {
    pub(crate) domain: String,
    pub(crate) persistent_keygen_id: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct GetPersistentKeygenIdResponse {
    pub(crate) keygen_id: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct VertexInfo {
    pub(crate) domain: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ListVerticesResponse {
    pub(crate) vertices: Vec<VertexInfo>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ClusterInfo {
    pub(crate) name: String,
}

#[derive(Deserialize, Debug)]
pub(crate) struct ListClustersResponse {
    pub(crate) clusters: Vec<ClusterInfo>,
}

#[derive(Serialize, Debug)]
pub(crate) struct AttachPolicyToKeyRequest {
    #[serde(flatten)]
    pub(crate) key_ident: KeyIdent,
    pub(crate) policy_name: ResourceName,
}
