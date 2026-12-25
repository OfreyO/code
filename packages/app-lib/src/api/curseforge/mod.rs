mod client;
pub(crate) mod content;
mod error;
mod install;
mod models;
pub(crate) mod modpack;

pub use client::CurseForgeClient;
pub use error::{CurseForgeError, CurseForgeManualDownloadRequired};
pub use install::install_mod;
pub use models::*;
pub use modpack::install_modpack;

/// Returns the API key saved by the user, or the key provided through the
/// `CURSEFORGE_API_KEY` environment variable when no override is saved.
pub async fn get_api_key() -> crate::Result<Option<String>> {
    let state = crate::State::get().await?;
    let mut conn = state.pool.acquire().await?;
    crate::state::Settings::get_curseforge_api_key(&mut conn).await
}

/// Saves a personal CurseForge API key. Blank values clear the override,
/// falling back to `CURSEFORGE_API_KEY` at runtime.
pub async fn set_api_key(api_key: Option<String>) -> crate::Result<()> {
    let state = crate::State::get().await?;
    let api_key = api_key
        .as_deref()
        .map(str::trim)
        .filter(|api_key| !api_key.is_empty());
    let mut conn = state.pool.acquire().await?;
    sqlx::query("UPDATE settings SET curseforge_api_key = ? WHERE id = 0")
        .bind(api_key)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn search_mods(
    query: &CurseForgeSearchQuery,
) -> crate::Result<CurseForgeSearchResponse> {
    CurseForgeClient::from_settings()
        .await?
        .search_mods(query)
        .await
}

pub async fn get_categories(
    project_type: CurseForgeContentType,
) -> crate::Result<Vec<CurseForgeCategory>> {
    CurseForgeClient::from_settings()
        .await?
        .get_categories(project_type)
        .await
}

pub async fn get_mod(mod_id: u64) -> crate::Result<CurseForgeMod> {
    CurseForgeClient::from_settings()
        .await?
        .get_mod(mod_id)
        .await
}

pub async fn get_mod_files(
    mod_id: u64,
    query: &CurseForgeFilesQuery,
) -> crate::Result<CurseForgeFilesResponse> {
    CurseForgeClient::from_settings()
        .await?
        .get_mod_files(mod_id, query)
        .await
}

pub async fn get_mod_file(
    mod_id: u64,
    file_id: u64,
) -> crate::Result<CurseForgeFile> {
    CurseForgeClient::from_settings()
        .await?
        .get_mod_file(mod_id, file_id)
        .await
}
