//! # Core Types and Data Structures
//!
//! This module provides the fundamental types and data structures used throughout the Vertex SDK.
//! It includes implementations for:
//!
//! - Resource identification (`KeyId`, `UUID`, `ResourceName`)
//! - Authentication (`APIKey`, `AdminToken`, `UserKey`)
//! - Network addressing (`HostAddress`)
//! - Configuration management (`ClusterConfig`, `VerticesMapper`)
//! - Access control (`User`, `SystemRole`)
//!
//! These types form the foundation of the SDK's type-safe approach to cluster management
//! and distributed cryptographic operations.

use crate::errors::VertexSdkError;
use derive_more::{Display, FromStr, Into};
use hex::{FromHex, ToHex};
use http::uri::Authority;
use http::HeaderValue;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{self, Debug};
use std::num::NonZeroU16;
use std::str;
use url::Url;
use uuid::Uuid;

const DEFAULT_VERTEX_SCHEME: &str = "https";

/// Unique identifier for keys within the system.
///
/// `KeyId` is implemented as a wrapper around a UUID to provide type safety
/// and domain-specific functionality for key identification. It includes
/// methods for creation, conversion, and serialization.
#[derive(
    Serialize,
    Deserialize,
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Copy,
    PartialOrd,
    Ord,
    Display,
    FromStr,
)]
pub struct KeyId(Uuid);

impl KeyId {
    /// Creates a new `KeyId` with a randomly generated UUID v4.
    ///
    /// # Examples
    /// ```
    /// use exchange_api_vault_client::types::KeyId;
    ///
    /// let key_id = KeyId::new();
    /// ```
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// Converts the `KeyId` into a 16-byte array.
    ///
    /// # Returns
    /// A fixed-size array containing the UUID bytes.
    pub fn to_slice(self) -> [u8; 16] {
        self.0.into_bytes()
    }

    /// Creates a `KeyId` from a 16-byte array.
    ///
    /// # Arguments
    /// * `bytes` - A reference to a 16-byte array containing the UUID data.
    pub fn from_slice(bytes: &[u8; 16]) -> Self {
        Self(Uuid::from_bytes(*bytes))
    }

    /// Creates a zero `KeyId` (nil UUID).
    ///
    /// Useful for initialization or sentinel values.
    pub fn zero() -> Self {
        Self(Uuid::nil())
    }
}

impl From<KeyId> for u128 {
    fn from(key_id: KeyId) -> Self {
        key_id.0.as_u128()
    }
}

impl TryFrom<String> for KeyId {
    type Error = VertexSdkError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Uuid::parse_str(&s)
            .map_err(|e| VertexSdkError::ParseKeyId(s.clone(), e))
            .map(Self)
    }
}

/// Host address within the system.
///
/// Wraps an HTTP Authority to provide a type-safe way to handle host addresses
/// with validation and serialization support. Supports both HTTP and HTTPS protocols.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HostAddress {
    pub(crate) authority: Authority,
    pub(crate) scheme: Option<String>,
}

impl HostAddress {
    /// Returns the string representation of the host address.
    pub fn as_str(&self) -> String {
        match &self.scheme {
            Some(scheme) => format!("{}://{}", scheme, self.authority.as_str()),
            None => self.authority.as_str().to_string(),
        }
    }
}

impl Display for HostAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for HostAddress {
    type Err = VertexSdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let base_url_str = s.to_string();
        let parsed_url = match Url::parse(&base_url_str) {
            Ok(url) if !url.scheme().is_empty() => url,
            _ => Url::parse(&format!("{DEFAULT_VERTEX_SCHEME}://{base_url_str}"))?,
        };

        Ok(Self {
            authority: Authority::from_str(parsed_url.host_str().ok_or(
                VertexSdkError::HostAddressNotFound("Invalid host address".to_string()),
            )?)
            .map_err(|_| VertexSdkError::HostAddressParseError(s.to_string()))?,
            scheme: Some(parsed_url.scheme().to_string()),
        })
    }
}

impl<'de> serde::Deserialize<'de> for HostAddress {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let authority_str = String::deserialize(deserializer)?;
        let deserialized = HostAddress::from_str(&authority_str)
            .map_err(|err| serde::de::Error::custom(err.to_string()))?;
        Ok(deserialized)
    }
}

impl serde::Serialize for HostAddress {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.as_str().serialize(serializer)
    }
}

/// API key for authentication and authorization.
///
/// Contains both the unique identifier and its string representation for
/// convenient access and serialization. Used for authenticating operations
/// within the system.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(transparent)]
pub struct APIKey(Uuid);

impl Display for APIKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Fixed-size UTF-8 string wrapper.
///
/// Provides a way to handle fixed-size UTF-8 strings with validation.
/// Generic over the size parameter N.
#[derive(Debug, Into)]
pub struct Str<const N: usize>([u8; N]);

impl<const N: usize> Str<N> {
    /// Creates a new `Str` from a byte array, validating UTF-8 encoding.
    ///
    /// # Arguments
    /// * `buf` - A fixed-size array of bytes to be validated as UTF-8.
    ///
    /// # Returns
    /// A Result containing either the valid Str or a UTF-8 error.
    #[inline]
    pub fn from_utf8(buf: [u8; N]) -> Result<Self, core::str::Utf8Error> {
        core::str::from_utf8(&buf)?;
        Ok(Self(buf))
    }
}

/// UUID wrapper providing hex encoding/decoding functionality.
#[derive(Debug, Clone, Copy)]
pub struct UUID([u8; 16]);

impl UUID {
    pub fn as_hex_str(&self) -> String {
        self.0.encode_hex::<String>()
    }
}

impl FromStr for UUID {
    type Err = VertexSdkError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = <[u8; 16]>::from_hex(s)
            .map_err(|e| VertexSdkError::HexParsingError(format!("Failed to parse hex: {}", e)))?;
        Ok(Self(bytes))
    }
}

impl<'de> Deserialize<'de> for UUID {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let hex_str = String::deserialize(deserializer)?;
        UUID::from_str(&hex_str).map_err(serde::de::Error::custom)
    }
}

impl Serialize for UUID {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.as_hex_str().serialize(serializer)
    }
}

/// Administrative access token.
///
/// Contains the authentication token used for administrative operations.
/// Provides methods for token management and validation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AdminToken {
    /// Token used for authentication and authorization.
    token: HeaderValue,
}

impl AdminToken {
    /// Creates a new AdminToken from a string.
    ///
    /// # Arguments
    /// * `token` - The token string to be used for authentication.
    ///
    /// # Returns
    /// A Result containing either the valid AdminToken or an error.
    pub fn new(token: String) -> Result<Self, VertexSdkError> {
        let header_value = HeaderValue::from_str(&token)
            .map_err(|e| VertexSdkError::InvalidHeaderValue(e.to_string()))?;
        Ok(Self {
            token: header_value,
        })
    }

    /// Retrieves the token as a string slice.
    pub fn retrieve_key(&self) -> Result<&str, VertexSdkError> {
        self.token
            .to_str()
            .map_err(|_| VertexSdkError::HeaderValueToStrError)
    }
}

impl Serialize for AdminToken {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.token.to_str().unwrap().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for AdminToken {
    fn deserialize<D>(deserializer: D) -> Result<AdminToken, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let token = String::deserialize(deserializer)?;
        AdminToken::new(token).map_err(serde::de::Error::custom)
    }
}

/// Generic resource name identifier.
///
/// Used for various resource identifiers such as `KeyName`, `UserName`,
/// `ClusterName`, etc. Provides a consistent way to handle resource naming
/// throughout the system.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Display)]
#[serde(transparent)]
pub struct ResourceName(String);

impl ResourceName {
    /// Returns the string slice of the resource name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for ResourceName {
    fn from(name: String) -> Self {
        Self(name)
    }
}

impl From<&str> for ResourceName {
    fn from(name: &str) -> Self {
        Self(name.to_string())
    }
}

/// User authentication entity.
///
/// Represents either an admin user or a regular user with their respective
/// authentication mechanisms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum User {
    /// Administrative user with full system access
    Admin(AdminToken),
    /// Regular user with specific permissions
    User {
        /// Unique identifier for the user
        user_id: Uuid,
        /// API key for user authentication
        api_key: APIKey,
    },
}

impl User {
    /// Checks if the user has administrative privileges.
    pub fn is_admin(&self) -> bool {
        matches!(self, User::Admin(_))
    }

    /// Retrieves the user's unique identifier.
    ///
    /// # Returns
    /// A Result containing either the user ID or an error for admin users.
    pub fn get_user_id(&self) -> Result<Uuid, VertexSdkError> {
        match self {
            User::Admin(_) => Err(VertexSdkError::AdminUserHasNoUserId),
            User::User { user_id, .. } => Ok(*user_id),
        }
    }

    /// Retrieves the authentication key.
    pub fn retrieve_key(&self) -> Result<String, VertexSdkError> {
        match self {
            User::Admin(token) => {
                let admin_token = token.retrieve_key()?;
                Ok(admin_token.to_string())
            }
            User::User { api_key, .. } => Ok(api_key.to_string()),
        }
    }
}

/// User-specific API key manager.
///
/// Manages the association between a user and their API key, providing
/// access control and authentication capabilities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserKey {
    /// Unique identifier for the user
    pub(crate) user_id: Uuid,
    /// Private API key for user authentication
    user_key: APIKey,
}

impl UserKey {
    /// Creates a new UserKey with the specified user ID and API key.
    pub fn new(user_id: Uuid, user_key: APIKey) -> Self {
        tracing::debug!("Created User with ID: {}", user_id);
        Self { user_id, user_key }
    }

    /// Retrieves a clone of the user's API key.
    pub fn retrieve_key(&self) -> APIKey {
        self.user_key.clone()
    }
}

/// String type alias for key generation identifiers.
pub type KeygenId = String;
pub type PemPublicKey = String;

#[derive(Debug, Clone, Copy)]
pub enum AlgorithmTypes {
    HmacSha256,
    Ed25519,
}

/// Maps host addresses to user data.
///
/// Provides a type-safe wrapper around a HashMap for managing user
/// associations with specific host addresses.
#[derive(Serialize, Deserialize, Clone)]
pub struct ClusterUserConfig(HashMap<HostAddress, User>);

impl ClusterUserConfig {
    /// Retrieves the user associated with a specific host address.
    pub fn get(&self, host: &HostAddress) -> Result<&User, VertexSdkError> {
        self.0
            .get(host)
            .ok_or_else(|| VertexSdkError::HostAddressNotFound(host.to_string()))
    }
}

impl From<HashMap<HostAddress, User>> for ClusterUserConfig {
    fn from(map: HashMap<HostAddress, User>) -> Self {
        ClusterUserConfig(map)
    }
}

impl From<ClusterUserConfig> for HashMap<HostAddress, User> {
    fn from(val: ClusterUserConfig) -> Self {
        val.0
    }
}

/// Maps host addresses to key identifiers.
///
/// Provides a type-safe wrapper around a HashMap for managing key
/// associations with specific host addresses.
#[derive(Clone)]
pub struct ClusterKey(HashMap<HostAddress, KeyIdent>, AlgorithmTypes);

impl ClusterKey {
    /// Retrieves the key identifier associated with a specific host address.
    ///
    /// # Arguments
    /// * `host` - The host address to look up
    ///
    /// # Returns
    /// A Result containing either the key identifier or a not found error.
    pub fn get(&self, host: &HostAddress) -> Result<&KeyIdent, VertexSdkError> {
        self.0
            .get(host)
            .ok_or_else(|| VertexSdkError::HostAddressNotFound(host.to_string()))
    }

    pub fn get_algorithm(&self) -> AlgorithmTypes {
        self.1
    }

    pub fn with_algorithm(mut self, signer_type: AlgorithmTypes) -> Self {
        self.1 = signer_type;
        self
    }
}

impl From<HashMap<HostAddress, KeyIdent>> for ClusterKey {
    fn from(map: HashMap<HostAddress, KeyIdent>) -> Self {
        ClusterKey(map, AlgorithmTypes::HmacSha256)
    }
}

/// Type alias for list of user key generation host associations.
pub type UserKeygenHostList = Vec<(HostAddress, User)>;

/// Maps vertices to their associated users.
///
/// Provides functionality for managing vertex-user associations and
/// retrieving vertex information.
#[derive(Serialize, Deserialize)]
pub struct VerticesMapper(HashMap<HostAddress, User>);

impl VerticesMapper {
    /// Returns a vector of all hostnames in the mapper.
    pub fn hostnames(&self) -> Vec<String> {
        self.0.keys().map(|host| host.as_str()).collect()
    }
}

impl From<HashMap<HostAddress, User>> for VerticesMapper {
    fn from(map: HashMap<HostAddress, User>) -> Self {
        VerticesMapper(map)
    }
}

impl From<VerticesMapper> for HashMap<HostAddress, User> {
    fn from(val: VerticesMapper) -> Self {
        val.0
    }
}

impl IntoIterator for VerticesMapper {
    type Item = (HostAddress, User);
    type IntoIter = <HashMap<HostAddress, User> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// Configuration for a cluster of vertices.
///
/// Contains the mapping of vertices to users and the cluster's name,
/// providing essential configuration data for cluster operations.
#[derive(Serialize, Deserialize)]
pub struct ClusterConfig {
    /// Mapping of vertices to their associated users
    pub(crate) vertices_mapper: VerticesMapper,
    /// Name of the cluster
    pub(crate) cluster_name: ResourceName,
}

impl ClusterConfig {
    /// Returns a vector of all hostnames in the cluster configuration.
    pub fn hostnames(&self) -> Vec<String> {
        self.vertices_mapper.hostnames()
    }
}

/// Non-zero party identifier.
///
/// Represents a unique party identifier within the system, ensuring
/// that the ID is never zero.
#[derive(Clone, Copy, PartialEq, Eq, Ord, PartialOrd, Hash, Debug, Serialize, Deserialize)]
pub struct PartyId(NonZeroU16);

impl PartyId {
    /// Creates a new non-zero PartyId from a u16 value.
    ///
    /// # Arguments
    /// * `id` - The ID value to use
    ///
    /// # Returns
    /// Some(PartyId) if the id is non-zero, None otherwise
    #[inline]
    #[must_use]
    pub const fn new(id: u16) -> Option<Self> {
        match NonZeroU16::new(id) {
            Some(id) => Some(Self(id)),
            None => None,
        }
    }

    /// Converts the PartyId to a little-endian byte array.
    pub fn to_le_bytes(self) -> [u8; 2] {
        let mut bytes = [0; 2];
        bytes.copy_from_slice(&self.0.get().to_le_bytes());
        bytes
    }
}

/// Identifier for a key in the system.
///
/// Can represent a key either by name or by ID, providing flexibility
/// in key identification while maintaining type safety.
#[derive(Clone, Debug, Serialize)]
pub enum KeyIdent {
    /// Identifies a key by its resource name
    #[serde(rename = "key_name")]
    KeyName(ResourceName),
    /// Identifies a key by its unique ID
    #[serde(rename = "key_id")]
    KeyId(KeyId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum SystemRole {
    #[serde(rename = "system_admin")]
    SystemAdmin,
    #[serde(rename = "policies_manager")]
    PoliciesManager,
    #[serde(rename = "resource_viewer")]
    ResourceViewer,
    #[serde(rename = "crypto_user")]
    CryptoUser,
    #[serde(rename = "keys_manager")]
    KeysManager,
    #[serde(rename = "keys_importer")]
    KeysImporter,
    #[serde(rename = "keys_exporter")]
    KeysExporter,
}

impl SystemRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SystemAdmin => "system_admin",
            Self::PoliciesManager => "policies_manager",
            Self::ResourceViewer => "resource_viewer",
            Self::CryptoUser => "crypto_user",
            Self::KeysManager => "keys_manager",
            Self::KeysImporter => "keys_importer",
            Self::KeysExporter => "keys_exporter",
        }
    }
}

impl std::fmt::Display for SystemRole {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::SystemAdmin => write!(f, "system_admin"),
            Self::PoliciesManager => write!(f, "policies_manager"),
            Self::ResourceViewer => write!(f, "resource_viewer"),
            Self::CryptoUser => write!(f, "crypto_user"),
            Self::KeysManager => write!(f, "keys_manager"),
            Self::KeysImporter => write!(f, "keys_importer"),
            Self::KeysExporter => write!(f, "keys_exporter"),
        }
    }
}

impl Default for SystemRole {
    fn default() -> SystemRole {
        Self::SystemAdmin
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Message(Vec<u8>);

impl Message {
    pub fn as_str(&self) -> String {
        hex::encode(&self.0)
    }
}

impl From<&str> for Message {
    fn from(s: &str) -> Self {
        let bytes = s.as_bytes().to_vec();
        Message(bytes)
    }
}

impl Serialize for Message {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        hex::encode(&self.0).serialize(serializer)
    }
}

#[derive(Clone)]
pub struct HmacSecret(Vec<u8>);

impl HmacSecret {
    pub fn as_str(&self) -> String {
        hex::encode(&self.0)
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl From<&str> for HmacSecret {
    fn from(s: &str) -> Self {
        let bytes = hex::decode(s).unwrap_or_else(|_| Vec::new());
        HmacSecret(bytes)
    }
}
