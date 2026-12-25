use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

use dashmap::DashMap;
use serde::Deserialize;
use uuid::Uuid;
use zip::ZipArchive;

use super::client::{CurseForgeClient, manual_download_required};
use super::error::CurseForgeError;
use super::install::download_verified_file;
use super::models::{
    CURSEFORGE_MODPACK_CLASS_ID, CurseForgeFile, CurseForgeInstalledFile,
    CurseForgeInstalledModpack, CurseForgeMod, curseforge_project_type,
};
use crate::install::model::InstallJobState;
use crate::install::{
    InstallPhaseDetails, InstallPhaseId, InstallProgress,
    InstallProgressReporter, InstallProgressSecondary,
};
use crate::state::instances::ContentSourceKind;
use crate::state::instances::commands::{
    ContentOrigin, InstallContent, install_stored_file,
};
use crate::state::{InstanceLink, ModLoader, ProjectType, State};

static INSTALLED_MODPACKS: LazyLock<DashMap<Uuid, CurseForgeInstalledModpack>> =
    LazyLock::new(DashMap::new);

struct PackFile {
    file: CurseForgeFile,
    mod_info: CurseForgeMod,
    project_type: ProjectType,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackManifest {
    #[serde(default)]
    manifest_type: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    version: Option<String>,
    minecraft: PackMinecraft,
    #[serde(default)]
    files: Vec<PackManifestFile>,
    #[serde(default)]
    overrides: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PackMinecraft {
    version: String,
    #[serde(default, rename = "modLoaders")]
    mod_loaders: Vec<PackModLoader>,
}

#[derive(Debug, Deserialize)]
struct PackModLoader {
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Debug, Deserialize)]
struct PackManifestFile {
    #[serde(rename = "projectID", alias = "projectId")]
    project_id: u64,
    #[serde(rename = "fileID", alias = "fileId")]
    file_id: u64,
    #[serde(default = "required_by_default")]
    required: bool,
}

fn required_by_default() -> bool {
    true
}

pub async fn install_modpack(
    mod_id: u64,
    file_id: u64,
) -> crate::Result<CurseForgeInstalledModpack> {
    let state = State::get().await?;
    let snapshot =
        crate::install::runner::create_curseforge_modpack(mod_id, file_id)
            .await?;
    let job_id = Uuid::parse_str(&snapshot.job_id).map_err(|err| {
        crate::ErrorKind::LauncherError(format!(
            "CurseForge modpack installation started with an invalid job id: {err}"
        ))
    })?;
    crate::install::runner::wait_for_job(job_id, &state.pool).await?;
    INSTALLED_MODPACKS
        .remove(&job_id)
        .map(|(_, result)| result)
        .ok_or_else(|| {
            crate::ErrorKind::LauncherError(
                "CurseForge modpack installation finished without a result"
                    .to_string(),
            )
            .into()
        })
}

fn modpack_details(title: Option<String>) -> InstallPhaseDetails {
    InstallPhaseDetails::Modpack {
        project_id: None,
        version_id: None,
        title,
    }
}

pub(crate) async fn install_modpack_in_job(
    job_id: Uuid,
    mod_id: u64,
    file_id: u64,
    job_state: &mut InstallJobState,
    state: &State,
) -> crate::Result<Option<String>> {
    crate::install::runner::update_progress(
        job_id,
        job_state,
        &state.pool,
        InstallPhaseId::ResolvingPack,
        modpack_details(None),
    )
    .await?;
    let client = CurseForgeClient::from_state(state).await?;

    let archive_file = client.get_mod_file(mod_id, file_id).await?;
    if archive_file.mod_id != mod_id {
        return Err(CurseForgeError::FileModMismatch {
            mod_id,
            file_id,
            actual_mod_id: archive_file.mod_id,
        }
        .into());
    }
    let mod_info = client.get_mod(mod_id).await?;
    if mod_info.class_id != CURSEFORGE_MODPACK_CLASS_ID {
        return Err(CurseForgeError::UnsupportedContentType {
            class_id: mod_info.class_id,
        }
        .into());
    }
    crate::install::runner::update_progress(
        job_id,
        job_state,
        &state.pool,
        InstallPhaseId::DownloadingPackFile,
        modpack_details(Some(mod_info.name.clone())),
    )
    .await?;

    let archive_path =
        download_verified_file(state, &client, &archive_file, &mod_info)
            .await?;
    crate::install::runner::update_progress(
        job_id,
        job_state,
        &state.pool,
        InstallPhaseId::ReadingPackManifest,
        modpack_details(Some(mod_info.name.clone())),
    )
    .await?;
    let manifest = read_manifest(&archive_path)?;
    if manifest.manifest_type.as_deref() != Some("minecraftModpack") {
        return Err(invalid_modpack("manifest is not a Minecraft modpack"));
    }
    let game_version = manifest.minecraft.version.trim().to_string();
    if game_version.is_empty() {
        return Err(invalid_modpack("manifest has no Minecraft version"));
    }

    let selected_loader = manifest
        .minecraft
        .mod_loaders
        .iter()
        .find(|loader| loader.primary)
        .or_else(|| manifest.minecraft.mod_loaders.first());
    let (loader, loader_version) = match selected_loader {
        Some(selected) => {
            let normalized = selected.id.to_ascii_lowercase();
            let (loader, version) =
                crate::api::pack::import::curseforge::parse_mod_loader(
                    &normalized,
                    &game_version,
                )
                .map_err(|error| {
                    invalid_modpack(&format!(
                        "invalid mod loader {}: {error}",
                        selected.id
                    ))
                })?;
            let resolved = crate::launcher::get_loader_version_from_profile(
                &game_version,
                loader,
                Some(version),
                &state.directories,
            )
            .await?
            .ok_or_else(|| {
                invalid_modpack(&format!(
                    "loader version {} is not available for Minecraft {game_version}",
                    selected.id
                ))
            })?;
            (loader, Some(resolved.id))
        }
        None => (ModLoader::Vanilla, None),
    };
    if loader == ModLoader::Vanilla && game_version.is_empty() {
        return Err(invalid_modpack("manifest has no Minecraft version"));
    }

    let name = manifest
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(&mod_info.name)
        .to_string();
    let version = manifest
        .version
        .as_deref()
        .map(str::trim)
        .filter(|version| !version.is_empty())
        .unwrap_or(&archive_file.file_name)
        .to_string();
    let icon_path = mod_info.logo.as_ref().and_then(|logo| {
        logo.thumbnail_url
            .clone()
            .filter(|url| !url.trim().is_empty())
            .or_else(|| logo.url.clone())
    });
    let metadata = crate::api::instance::create(
        name.clone(),
        game_version.clone(),
        loader,
        loader_version.clone(),
        icon_path.clone(),
        None,
        InstanceLink::CurseForgeModpack {
            mod_id,
            file_id,
            name: Some(name.clone()),
            version_number: Some(version.clone()),
            filename: Some(archive_file.file_name.clone()),
        },
    )
    .await?;
    let instance_id = metadata.instance.id.clone();
    let instance_root =
        crate::api::instance::get_full_path(&instance_id).await?;
    crate::install::runner::set_display(job_state, name.clone(), icon_path);
    crate::install::runner::set_instance_id(job_state, instance_id.clone());
    crate::install::runner::update_progress(
        job_id,
        job_state,
        &state.pool,
        InstallPhaseId::PreparingInstance,
        InstallPhaseDetails::Instance { name: name.clone() },
    )
    .await?;
    let reporter = InstallProgressReporter::new(
        job_id,
        job_state.clone(),
        state.pool.clone(),
    );
    reporter
        .update(
            InstallPhaseId::ResolvingPack,
            None,
            modpack_details(Some(name.clone())),
        )
        .await?;

    let mut skipped_optional = 0usize;
    let mut seen_files = HashSet::new();
    let mut resolved = Vec::new();
    let mut manual_downloads = Vec::new();
    for manifest_file in &manifest.files {
        if !manifest_file.required {
            skipped_optional += 1;
            continue;
        }
        if !seen_files.insert((manifest_file.project_id, manifest_file.file_id))
        {
            continue;
        }
        let file = client
            .get_mod_file(manifest_file.project_id, manifest_file.file_id)
            .await?;
        if file.mod_id != manifest_file.project_id {
            return Err(CurseForgeError::FileModMismatch {
                mod_id: manifest_file.project_id,
                file_id: manifest_file.file_id,
                actual_mod_id: file.mod_id,
            }
            .into());
        }
        let project_info = client.get_mod(manifest_file.project_id).await?;
        if project_info.class_id == CURSEFORGE_MODPACK_CLASS_ID {
            return Err(invalid_modpack("nested modpacks are not supported"));
        }
        let project_type = curseforge_project_type(project_info.class_id)
            .ok_or(CurseForgeError::UnsupportedContentType {
                class_id: project_info.class_id,
            })?;
        if project_type == ProjectType::Mod && loader == ModLoader::Vanilla {
            return Err(invalid_modpack(
                "the modpack lists mod files without a mod loader",
            ));
        }
        let download_available = file.is_available()
            && file
                .download_url
                .as_deref()
                .is_some_and(|url| !url.trim().is_empty());
        if !download_available {
            manual_downloads.push(manual_download_required(
                &project_info,
                file.id,
                Some(&file.file_name),
            ));
            continue;
        }
        if !path_util::is_safe_file_name(&file.file_name) {
            return Err(CurseForgeError::InvalidFileName {
                file_id: file.id,
                file_name: file.file_name,
            }
            .into());
        }
        resolved.push(PackFile {
            file,
            mod_info: project_info,
            project_type,
        });
    }

    let total = resolved.len() as u64;
    let total_bytes = resolved
        .iter()
        .map(|entry| entry.file.file_length)
        .sum::<u64>();
    let mut downloaded_bytes = 0u64;
    reporter
        .update(
            InstallPhaseId::DownloadingContent,
            (total > 0).then_some(InstallProgress {
                current: 0,
                total,
                secondary: None,
            }),
            InstallPhaseDetails::Empty,
        )
        .await?;
    let mut installed = Vec::with_capacity(resolved.len());
    for (index, entry) in resolved.into_iter().enumerate() {
        downloaded_bytes =
            downloaded_bytes.saturating_add(entry.file.file_length);
        let temp_path = download_verified_file(
            state,
            &client,
            &entry.file,
            &entry.mod_info,
        )
        .await?;
        let stored_file =
            state.content_store.store_file(temp_path.as_ref()).await?;
        let requested_path = format!(
            "{}/{}",
            entry.project_type.get_folder(),
            entry.file.file_name
        );
        let installed_path = install_stored_file(
            &instance_id,
            InstallContent {
                requested_path: &requested_path,
                stored_file: &stored_file,
                project_type: entry.project_type,
                source_kind: ContentSourceKind::Local,
                origin: None::<ContentOrigin<'_>>,
                enabled_override: None,
                previous_path: None,
            },
            state,
        )
        .await?;
        reporter
            .update(
                InstallPhaseId::DownloadingContent,
                Some(InstallProgress {
                    current: index as u64 + 1,
                    total,
                    secondary: (total_bytes > 0).then_some(
                        InstallProgressSecondary {
                            current: downloaded_bytes.min(total_bytes),
                            total: total_bytes,
                        },
                    ),
                }),
                InstallPhaseDetails::Empty,
            )
            .await?;
        installed.push(CurseForgeInstalledFile {
            mod_id: entry.file.mod_id,
            file_id: entry.file.id,
            mod_name: entry.mod_info.name,
            file_name: entry.file.file_name,
            path: installed_path,
        });
    }

    reporter
        .update(
            InstallPhaseId::ExtractingOverrides,
            None,
            modpack_details(Some(name.clone())),
        )
        .await?;
    let overrides = manifest.overrides.as_deref().unwrap_or("overrides");
    extract_overrides(&archive_path, &instance_root, overrides)?;
    crate::launcher::install_minecraft_for_instance_id_with_reporter(
        &instance_id,
        false,
        Some(reporter),
        state,
    )
    .await?;

    INSTALLED_MODPACKS.insert(
        job_id,
        CurseForgeInstalledModpack {
            instance_id: instance_id.clone(),
            name,
            version,
            game_version,
            loader,
            loader_version,
            installed,
            manual_downloads,
            skipped_optional,
        },
    );
    Ok(Some(instance_id))
}

fn invalid_modpack(message: &str) -> crate::Error {
    CurseForgeError::InvalidModpack(message.to_string()).into()
}

fn read_manifest(path: &Path) -> crate::Result<PackManifest> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(|error| {
        invalid_modpack(&format!("unreadable archive: {error}"))
    })?;
    let mut manifest = archive.by_name("manifest.json").map_err(|error| {
        invalid_modpack(&format!("manifest.json is missing: {error}"))
    })?;
    let mut contents = String::new();
    manifest.read_to_string(&mut contents)?;
    serde_json::from_str(&contents).map_err(|error| {
        invalid_modpack(&format!("invalid manifest.json: {error}"))
    })
}

fn extract_overrides(
    archive_path: &Path,
    instance_root: &Path,
    overrides: &str,
) -> crate::Result<()> {
    let prefix = overrides.replace('\\', "/").trim_matches('/').to_string();
    if prefix.is_empty() {
        return Ok(());
    }
    let archive_file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(archive_file).map_err(|error| {
        invalid_modpack(&format!("unreadable archive: {error}"))
    })?;
    let prefix = format!("{prefix}/");
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| {
            invalid_modpack(&format!("unreadable archive entry: {error}"))
        })?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|error| {
                invalid_modpack(&format!("invalid archive entry name: {error}"))
            })?
            .replace('\\', "/");
        let Some(relative) = name.strip_prefix(&prefix) else {
            continue;
        };
        if relative.is_empty() {
            continue;
        }
        crate::state::content_store::validate_relative(relative)?;
        let destination = instance_root.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut output = File::create(destination)?;
        std::io::copy(&mut entry, &mut output)?;
    }
    Ok(())
}
