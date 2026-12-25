use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use theseus::error_code;

pub mod auth;
pub mod import;
pub mod install;
pub mod instance;
pub mod jre;
pub mod logs;
pub mod metadata;
pub mod minecraft_skins;
pub mod mr_auth;
pub mod onboarding_checklist;
pub mod process;
pub mod reports;
pub mod settings;
pub mod shortcuts;
pub mod tags;
mod thumbnails;
pub mod users;
pub mod utils;

pub mod cache;
pub mod curseforge;
pub mod files;
pub mod friends;
pub mod worlds;

mod oauth_utils;

pub type Result<T> = std::result::Result<T, CommandError>;

#[derive(Debug)]
pub struct CommandError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for CommandError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl Serialize for CommandError {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        tracing::warn!("{:?}", self.0);

        let manual_download = self.0.chain().find_map(|cause| {
            cause.downcast_ref::<
                theseus::curseforge::CurseForgeManualDownloadRequired,
            >()
        });
        let mut state = serializer.serialize_struct(
            "CommandError",
            if manual_download.is_some() { 3 } else { 2 },
        )?;
        state.serialize_field("message", &format!("{:#}", self.0))?;
        state.serialize_field("code", error_code(&self.0))?;
        if let Some(manual_download) = manual_download {
            state.serialize_field("data", manual_download)?;
        }
        state.end()
    }
}
