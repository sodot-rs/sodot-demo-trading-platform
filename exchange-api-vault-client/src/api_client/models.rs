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
pub(crate) trait SignRequest: Serialize {
    fn new(key_ident: KeyIdent, room_uuid: UUID, message: Message) -> Self;
}

#[derive(Serialize, Debug)]
pub(crate) struct BaseSignRequest {
    #[serde(flatten)]
    pub(crate) key_ident: KeyIdent,
    pub(crate) room_uuid: UUID,
}

#[derive(Serialize, Debug)]
pub(crate) struct HmacSignRequest {
    #[serde(flatten)]
    pub(crate) base: BaseSignRequest,
    pub(crate) message: Message,
}

impl SignRequest for HmacSignRequest {
    fn new(key_ident: KeyIdent, room_uuid: UUID, message: Message) -> Self {
        Self {
            base: BaseSignRequest {
                key_ident,
                room_uuid,
            },
            message,
        }
    }
}

#[derive(Serialize, Debug)]
pub(crate) struct Ed25519SignRequest {
    #[serde(flatten)]
    pub(crate) base: BaseSignRequest,
    pub(crate) msg: Message,
}

impl SignRequest for Ed25519SignRequest {
    fn new(key_ident: KeyIdent, room_uuid: UUID, message: Message) -> Self {
        Self {
            base: BaseSignRequest {
                key_ident,
                room_uuid,
            },
            msg: message,
        }
    }
}
#[derive(Serialize, Debug)]
pub(crate) struct KeygenRequest {
    pub(crate) room_uuid: UUID,
    pub(crate) key_name: ResourceName,
    pub(crate) num_parties: NonZeroU16,
    pub(crate) threshold: NonZeroU16,
    pub(crate) cluster_name: ResourceName,
}

#[derive(Serialize, Debug, Deserialize)]
pub(crate) struct KeygenResponse {
    pub(crate) key_id: Option<String>,
}

#[derive(Serialize, Debug)]
pub(crate) struct DerivePubkeyRequest {
    pub(crate) key_name: ResourceName,
    pub(crate) derivation_path: Vec<u32>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct SignResponse {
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
