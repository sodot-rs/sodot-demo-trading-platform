//! # Error Handling for Vertex SDK
//!
//! This module provides a comprehensive error handling system for the Vertex SDK.
//! It defines all possible error cases that can occur during SDK operations,
//! from basic validation to complex distributed operations.
//!
//! ## Error Categories
//!
//! The errors are organized into several categories:
//! - Parsing and Validation Errors
//! - Authentication and Authorization Errors
//! - Operational Errors
//! - Network and Communication Errors
//! - Cryptographic Operation Errors
//!
use http::uri::InvalidUri;
use thiserror::Error;

/// Comprehensive error type for the Vertex SDK.
///
/// This enum encapsulates all potential errors that can occur during SDK operations.
/// It provides detailed context and appropriate error messages for each failure case,
/// helping developers quickly identify and resolve issues.
#[derive(Debug, Error)]
pub enum VertexSdkError {
    /// Failed to parse a key identifier from a string.
    #[error("Failed to parse KeyId from string: {0}")]
    ParseKeyId(String, #[source] uuid::Error),

    /// Failed to parse an API key from a string.
    #[error("Failed to parse APIKey from string: {0}")]
    ParseAPIKey(String, #[source] uuid::Error),

    /// Attempted operation requires user assignment.
    #[error("User must be assigned to Vertex to accomplish this action")]
    UserNotAssigned,

    /// Operation requires administrative privileges.
    #[error("Cluster must be defined with an admin token")]
    AdminTokenRequired,

    /// UUID parsing failed.
    #[error("Failed to parse UUID from string")]
    ParseUUID,

    /// Key identifier lookup failed.
    #[error("Didn't manage to find key_id by name: {0}")]
    KeyIdNotFound(String),

    /// Cryptographic signature verification failed.
    #[error("Signatures do not match")]
    SignatureMismatch,

    /// API client error occurred during operation.
    #[error("API client error: {0}")]
    ApiClientError(String),

    /// Health check operation failed.
    #[error("Health check failed")]
    HealthCheckError,

    /// User creation operation failed.
    #[error("Failed to create user")]
    CreateUserError,

    /// Custom role user creation failed.
    #[error("Failed to create user with custom roles")]
    CreateUserCustomRolesError,

    /// Room creation operation failed.
    #[error("Failed to create room")]
    CreateRoomError,

    /// Secret share import operation failed.
    #[error("Failed to import secret share")]
    ImportSecretShareError,

    /// Cluster creation operation failed.
    #[error("Failed create cluster")]
    CreateClusterError,

    /// Vertex insertion operation failed.
    #[error("Failed to insert vertex")]
    InsertVertexError,

    /// Key creation operation failed.
    #[error("Failed to create key")]
    CreateKeyError,

    /// System key listing operation failed.
    #[error("Failed to list all system keys")]
    ListAllSystemKeysError,

    /// User key listing operation failed.
    #[error("Failed to list all user keys")]
    ListAllUserKeysError,

    /// Host address parsing failed.
    #[error("Failed to parse authority from URI. More details: {0}, provided HostName: {1}")]
    InvalidHostAddressError(InvalidUri, String),

    /// Invalid vertex count provided.
    #[error("Invalid number of vertices; must be exactly one or three.")]
    InvalidNumberOfVertices,

    /// Random vertex selection failed.
    #[error("Failed to choose a random vertex")]
    RandomVerteicesChoiceError,

    /// HMAC midstate conversion failed.
    #[error("HMAC Cryptography Error: Failed to convert midstate block length to u64.")]
    HmacMidstateConversionError,

    /// Message encoding validation failed.
    #[error("Message encoding error: The provided message contains invalid or unsupported characters. Please ensure your message is properly encoded as UTF-8.")]
    InvalidMessageEncoding,

    /// Invalid HTTP header value.
    #[error("Invalid HTTP header value: The provided header value is invalid: {0}")]
    InvalidHeaderValue(String),

    /// Header value string conversion failed.
    #[error("Failed to convert header value to string")]
    HeaderValueToStrError,

    /// Hex string parsing failed.
    #[error("Failed to parse hex: {0}")]
    HexParsingError(String),

    /// Secret share serialization failed.
    #[error("Failed to serialize secret share: {0}")]
    SerializationError(String),

    /// URL parsing failed.
    #[error("Failed to parse HostAddress into Url struct")]
    ParseError(#[from] url::ParseError),

    /// Health check failed for one or more vertices.
    #[error("One or more vertices failed health check")]
    VertexHealthCheckFailed,

    /// Key identifier not provided.
    #[error("Key ID or name required")]
    KeyIdOrNameRequired,

    /// Host address parsing failed.
    #[error("Failed to parse the host address into Authority. HostName: {0}")]
    HostAddressParseError(String),

    /// Key identifier not provided.
    #[error("Key Id or name required")]
    KeyIdentRequired,

    /// Missing persistent keygen ID.
    #[error("Persistent keygen ID required for vertex insertion into cluster")]
    PersistentKeygenIdRequired,

    /// Host address not found in cluster.
    #[error("One of the host addresses provided in the user config was not found in the cluster. Ensure the user token is suitable for the cluster. Host address: {0}")]
    HostAddressNotFound(String),

    /// Missing persistent keygen ID for cluster vertices.
    #[error("Every vertex in the cluster must have a persistent keygen ID to be inserted into the cluster.")]
    MissingPersistentKeygenId,

    /// Attempted to get user ID for admin user.
    #[error("Admin user has no user ID")]
    AdminUserHasNoUserId,

    /// API request failed.
    #[error("API request failed: {0}")]
    ApiRequestFailed(String),

    /// API response parsing failed.
    #[error("Failed to parse API response: {0}")]
    ApiResponseParseError(String),

    /// API authentication failed.
    #[error("API authentication failed: {0}")]
    ApiAuthenticationError(String),

    /// Connection to API server failed.
    #[error("Failed to connect to API server: {0}")]
    ApiConnectionError(String),

    /// API server returned an error.
    #[error("API server error: {status_code} - {message}")]
    ApiServerError { status_code: u16, message: String },

    /// Input validation error for general cases.
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Empty vertices list")]
    EmptyVerticesList,

    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),

    #[error("Vertex already inserted into other vertex")]
    VertexAlreadyInserted,
}
