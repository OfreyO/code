use crate::api::Result;
use tauri::Runtime;
use theseus::curseforge::{
    CurseForgeCategory, CurseForgeContentType, CurseForgeFile,
    CurseForgeFilesQuery, CurseForgeFilesResponse, CurseForgeInstallResult,
    CurseForgeInstalledModpack, CurseForgeMod, CurseForgeSearchQuery,
    CurseForgeSearchResponse,
};

pub fn init<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("curseforge")
        .invoke_handler(tauri::generate_handler![
            curseforge_has_api_key,
            curseforge_set_api_key,
            curseforge_search_mods,
            curseforge_get_mod,
            curseforge_get_mod_files,
            curseforge_get_mod_file,
            curseforge_get_categories,
            curseforge_install_mod,
            curseforge_install_modpack,
        ])
        .build()
}

#[tauri::command]
pub async fn curseforge_has_api_key() -> Result<bool> {
    Ok(theseus::curseforge::get_api_key().await?.is_some())
}

#[tauri::command]
pub async fn curseforge_set_api_key(api_key: Option<String>) -> Result<()> {
    Ok(theseus::curseforge::set_api_key(api_key).await?)
}

#[tauri::command]
pub async fn curseforge_search_mods(
    query: CurseForgeSearchQuery,
) -> Result<CurseForgeSearchResponse> {
    Ok(theseus::curseforge::search_mods(&query).await?)
}

#[tauri::command]
pub async fn curseforge_get_categories(
    project_type: CurseForgeContentType,
) -> Result<Vec<CurseForgeCategory>> {
    Ok(theseus::curseforge::get_categories(project_type).await?)
}

#[tauri::command]
pub async fn curseforge_get_mod(mod_id: u64) -> Result<CurseForgeMod> {
    Ok(theseus::curseforge::get_mod(mod_id).await?)
}

#[tauri::command]
pub async fn curseforge_get_mod_files(
    mod_id: u64,
    query: CurseForgeFilesQuery,
) -> Result<CurseForgeFilesResponse> {
    Ok(theseus::curseforge::get_mod_files(mod_id, &query).await?)
}

#[tauri::command]
pub async fn curseforge_get_mod_file(
    mod_id: u64,
    file_id: u64,
) -> Result<CurseForgeFile> {
    Ok(theseus::curseforge::get_mod_file(mod_id, file_id).await?)
}

#[tauri::command]
pub async fn curseforge_install_mod(
    instance_id: String,
    mod_id: u64,
    file_id: Option<u64>,
) -> Result<CurseForgeInstallResult> {
    Ok(theseus::curseforge::install_mod(&instance_id, mod_id, file_id).await?)
}

#[tauri::command]
pub async fn curseforge_install_modpack(
    mod_id: u64,
    file_id: u64,
) -> Result<CurseForgeInstalledModpack> {
    Ok(theseus::curseforge::install_modpack(mod_id, file_id).await?)
}
