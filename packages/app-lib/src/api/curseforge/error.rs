use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, thiserror::Error,
)]
#[serde(rename_all = "camelCase")]
#[error(
    "CurseForge does not allow third-party downloads for this file. Download mod {mod_id}, file {file_id} manually from {file_url}"
)]
pub struct CurseForgeManualDownloadRequired {
    pub mod_id: u64,
    pub file_id: u64,
    pub mod_url: String,
    pub file_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mod_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum CurseForgeError {
    #[error(
        "CurseForge API key is not configured. Add one in launcher settings or set CURSEFORGE_API_KEY"
    )]
    MissingApiKey,

    #[error("CurseForge API request failed ({status}): {message}")]
    Api { status: u16, message: String },

    #[error("failed to decode CurseForge API response: {0}")]
    InvalidResponse(String),

    #[error("invalid CurseForge modpack: {0}")]
    InvalidModpack(String),

    #[error("unsupported CurseForge content class: {class_id}")]
    UnsupportedContentType { class_id: u64 },

    #[error("CurseForge HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error(
        "CurseForge download for file {file_id} failed with HTTP status {status}"
    )]
    DownloadFailed { file_id: u64, status: u16 },

    #[error(transparent)]
    ManualDownloadRequired(#[from] CurseForgeManualDownloadRequired),

    #[error("CurseForge file {file_id} has no SHA-1 or MD5 checksum")]
    MissingChecksum { file_id: u64 },

    #[error(
        "checksum mismatch for CurseForge file {file_id} ({algorithm}): expected {expected}, got {actual}"
    )]
    ChecksumMismatch {
        file_id: u64,
        algorithm: &'static str,
        expected: String,
        actual: String,
    },

    #[error(
        "CurseForge returned an invalid download URL for file {file_id}: {reason}"
    )]
    InvalidDownloadUrl { file_id: u64, reason: String },

    #[error(
        "CurseForge returned an invalid filename for file {file_id}: {file_name}"
    )]
    InvalidFileName { file_id: u64, file_name: String },

    #[error(
        "CurseForge file {file_id} belongs to mod {actual_mod_id}, not mod {mod_id}"
    )]
    FileModMismatch {
        mod_id: u64,
        file_id: u64,
        actual_mod_id: u64,
    },

    #[error(
        "CurseForge mod {mod_id} has no available file for Minecraft {game_version}"
    )]
    NoCompatibleFile { mod_id: u64, game_version: String },

    #[error(
        "CurseForge file {file_id} size mismatch: expected {expected} bytes, got {actual} bytes"
    )]
    FileSizeMismatch {
        file_id: u64,
        expected: u64,
        actual: u64,
    },
}

impl CurseForgeError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::MissingApiKey => "curseforge_api_key_missing",
            Self::Api { .. } => "curseforge_api_error",
            Self::InvalidResponse(_) => "curseforge_invalid_response",
            Self::InvalidModpack(_) => "curseforge_invalid_modpack",
            Self::UnsupportedContentType { .. } => {
                "curseforge_unsupported_content_type"
            }
            Self::Http(_) => "curseforge_request_failed",
            Self::DownloadFailed { .. } => "curseforge_download_failed",
            Self::ManualDownloadRequired(_) => {
                "curseforge_manual_download_required"
            }
            Self::MissingChecksum { .. }
            | Self::ChecksumMismatch { .. }
            | Self::FileSizeMismatch { .. } => "curseforge_checksum_error",
            Self::InvalidDownloadUrl { .. } | Self::InvalidFileName { .. } => {
                "curseforge_invalid_file"
            }
            Self::FileModMismatch { .. } => "curseforge_invalid_file",
            Self::NoCompatibleFile { .. } => "curseforge_no_compatible_file",
        }
    }
}
