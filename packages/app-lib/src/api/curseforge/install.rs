use std::collections::HashSet;

use md5::{Digest as _, Md5};
use sha1_smol::Sha1;
use tokio::io::AsyncWriteExt;

use super::client::{CurseForgeClient, manual_download_required};
use super::error::CurseForgeError;
use super::models::{
    CURSEFORGE_REQUIRED_DEPENDENCY, CurseForgeFile, CurseForgeFilesQuery,
    CurseForgeInstalledFile, CurseForgeMod, CurseForgeModLoader,
    curseforge_project_type,
};
use crate::state::instances::commands::{
    InstallContent, install_curseforge_file,
};
use crate::state::instances::{ContentSourceKind, get_instance};
use crate::state::{ModLoader, ProjectType, State};

struct ResolvedFile {
    file: CurseForgeFile,
    mod_info: CurseForgeMod,
    project_type: ProjectType,
}

pub async fn install_mod(
    instance_id: &str,
    mod_id: u64,
    file_id: Option<u64>,
) -> crate::Result<super::models::CurseForgeInstallResult> {
    let state = State::get().await?;
    let instance =
        get_instance(instance_id, &state.pool)
            .await?
            .ok_or_else(|| {
                crate::ErrorKind::InputError(format!(
                    "unknown instance: {instance_id}"
                ))
            })?;
    let game_version = instance.applied_content_set.game_version.clone();
    let loader = curseforge_loader(instance.applied_content_set.loader);

    let client = CurseForgeClient::from_state(&state).await?;
    let file_id = match file_id {
        Some(id) => id,
        None => {
            let project = client.get_mod(mod_id).await?;
            let kind = curseforge_project_type(project.class_id).ok_or(
                CurseForgeError::UnsupportedContentType {
                    class_id: project.class_id,
                },
            )?;
            latest_compatible_file(
                &client,
                mod_id,
                kind,
                &game_version,
                loader,
                instance.instance.update_channel,
            )
            .await?
            .id
        }
    };
    let mut resolved = Vec::new();
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    resolve_file(
        &client,
        mod_id,
        file_id,
        &game_version,
        loader,
        &mut resolved,
        &mut visiting,
        &mut visited,
    )
    .await?;

    // An installed dependency can be pinned or disabled. Leave it as-is.
    if resolved.len() > 1 {
        let existing = sqlx::query_scalar::<_, i64>(
            "SELECT f.mod_id FROM instance_files i JOIN curseforge_files f ON f.sha1=i.sha1
             WHERE i.instance_id=? AND i.missing=0"
        ).bind(instance_id).fetch_all(&state.pool).await?;
        resolved.retain(|entry| {
            entry.mod_info.id == mod_id
                || !existing.contains(&(entry.mod_info.id as i64))
        });
    }

    // Refuse the whole install before writing anything if any file cannot
    // be downloaded automatically or has an unsafe filename.
    for entry in &resolved {
        if entry
            .file
            .download_url
            .as_deref()
            .map(str::trim)
            .is_none_or(str::is_empty)
        {
            return Err(manual_download_required(
                &entry.mod_info,
                entry.file.id,
                Some(&entry.file.file_name),
            )
            .into());
        }
        if !path_util::is_safe_file_name(&entry.file.file_name) {
            return Err(CurseForgeError::InvalidFileName {
                file_id: entry.file.id,
                file_name: entry.file.file_name.clone(),
            }
            .into());
        }
    }

    let mut installed = Vec::with_capacity(resolved.len());
    for entry in resolved {
        let ResolvedFile {
            file,
            mod_info,
            project_type,
        } = entry;
        let temp_path =
            download_verified_file(&state, &client, &file, &mod_info).await?;
        let stored_file =
            state.content_store.store_file(temp_path.as_ref()).await?;
        let requested_path =
            format!("{}/{}", project_type.get_folder(), file.file_name);
        let hash = match file.sha1() {
            Some(hash) => hash.to_ascii_lowercase(),
            None => {
                crate::util::fetch::sha1_file_async(&stored_file.path)
                    .await?
                    .1
            }
        };
        super::content::remember(&state.pool, &hash, &mod_info, &file).await?;
        let installed_path = install_curseforge_file(
            instance_id,
            mod_info.id,
            mod_info.id != mod_id,
            InstallContent {
                requested_path: &requested_path,
                stored_file: &stored_file,
                project_type,
                source_kind: ContentSourceKind::Local,
                origin: None,
                enabled_override: None,
                previous_path: None,
            },
            &state,
        )
        .await?;

        installed.push(CurseForgeInstalledFile {
            mod_id: file.mod_id,
            file_id: file.id,
            mod_name: mod_info.name,
            file_name: file.file_name,
            path: installed_path,
        });
    }

    Ok(super::models::CurseForgeInstallResult { installed })
}

pub(super) async fn download_verified_file(
    state: &State,
    client: &CurseForgeClient,
    file: &CurseForgeFile,
    mod_info: &CurseForgeMod,
) -> crate::Result<tempfile::TempPath> {
    let expected_sha1 = file.sha1().map(str::to_ascii_lowercase);
    let expected_md5 = file.md5().map(str::to_ascii_lowercase);
    if expected_sha1.is_none() && expected_md5.is_none() {
        return Err(
            CurseForgeError::MissingChecksum { file_id: file.id }.into()
        );
    }
    if file.file_length > 0 {
        state
            .content_store
            .require_staging_space(file.file_length)?;
    }

    let mut response = client.download_response(file, mod_info).await?;
    let (mut temp_file, temp_path) = state.content_store.temporary().await?;
    let mut sha1 = Sha1::new();
    let mut md5 = Md5::new();
    let mut size = 0u64;

    while let Some(chunk) =
        response.chunk().await.map_err(CurseForgeError::Http)?
    {
        temp_file.write_all(&chunk).await?;
        sha1.update(&chunk);
        md5.update(&chunk);
        size = size.saturating_add(chunk.len() as u64);
    }
    temp_file.flush().await?;
    temp_file.sync_all().await?;
    drop(temp_file);

    if file.file_length > 0 && size != file.file_length {
        return Err(CurseForgeError::FileSizeMismatch {
            file_id: file.id,
            expected: file.file_length,
            actual: size,
        }
        .into());
    }
    if let Some(expected) = expected_sha1 {
        let actual = sha1.digest().to_string();
        if !actual.eq_ignore_ascii_case(&expected) {
            return Err(CurseForgeError::ChecksumMismatch {
                file_id: file.id,
                algorithm: "SHA-1",
                expected,
                actual,
            }
            .into());
        }
    }
    if let Some(expected) = expected_md5 {
        let actual =
            crate::util::content_hash::encode_hex(md5.finalize().as_slice());
        if !actual.eq_ignore_ascii_case(&expected) {
            return Err(CurseForgeError::ChecksumMismatch {
                file_id: file.id,
                algorithm: "MD5",
                expected,
                actual,
            }
            .into());
        }
    }

    Ok(temp_path)
}

#[allow(clippy::too_many_arguments)]
async fn resolve_file(
    client: &CurseForgeClient,
    mod_id: u64,
    file_id: u64,
    game_version: &str,
    loader: Option<CurseForgeModLoader>,
    resolved: &mut Vec<ResolvedFile>,
    visiting: &mut HashSet<u64>,
    visited: &mut HashSet<u64>,
) -> crate::Result<()> {
    if visited.contains(&mod_id) || !visiting.insert(mod_id) {
        return Ok(());
    }

    let result = resolve_file_inner(
        client,
        mod_id,
        file_id,
        game_version,
        loader,
        resolved,
        visiting,
        visited,
    )
    .await;
    visiting.remove(&mod_id);
    if result.is_ok() {
        visited.insert(mod_id);
    }
    result
}

#[allow(clippy::too_many_arguments)]
async fn resolve_file_inner(
    client: &CurseForgeClient,
    mod_id: u64,
    file_id: u64,
    game_version: &str,
    loader: Option<CurseForgeModLoader>,
    resolved: &mut Vec<ResolvedFile>,
    visiting: &mut HashSet<u64>,
    visited: &mut HashSet<u64>,
) -> crate::Result<()> {
    let file = client.get_mod_file(mod_id, file_id).await?;
    if file.mod_id != mod_id {
        return Err(CurseForgeError::FileModMismatch {
            mod_id,
            file_id,
            actual_mod_id: file.mod_id,
        }
        .into());
    }

    let mod_info = client.get_mod(mod_id).await?;
    let project_type = curseforge_project_type(mod_info.class_id).ok_or(
        CurseForgeError::UnsupportedContentType {
            class_id: mod_info.class_id,
        },
    )?;
    if project_type == ProjectType::Mod && loader.is_none() {
        return Err(CurseForgeError::NoCompatibleFile {
            mod_id,
            game_version: game_version.to_string(),
        }
        .into());
    }

    for dependency in &file.dependencies {
        if dependency.relation_type != CURSEFORGE_REQUIRED_DEPENDENCY
            || dependency.mod_id == 0
        {
            continue;
        }
        let dependency_file_id =
            match dependency.file_id.filter(|file_id| *file_id != 0) {
                Some(file_id) => file_id,
                None => {
                    let dependency_info =
                        client.get_mod(dependency.mod_id).await?;
                    let dependency_type =
                        curseforge_project_type(dependency_info.class_id)
                            .ok_or(CurseForgeError::UnsupportedContentType {
                                class_id: dependency_info.class_id,
                            })?;
                    latest_compatible_file(
                        client,
                        dependency.mod_id,
                        dependency_type,
                        game_version,
                        loader,
                        crate::state::ReleaseChannel::Release,
                    )
                    .await?
                    .id
                }
            };
        Box::pin(resolve_file(
            client,
            dependency.mod_id,
            dependency_file_id,
            game_version,
            loader,
            resolved,
            visiting,
            visited,
        ))
        .await?;
    }

    resolved.push(ResolvedFile {
        file,
        mod_info,
        project_type,
    });
    Ok(())
}

pub(super) async fn latest_compatible_file(
    client: &CurseForgeClient,
    mod_id: u64,
    project_type: ProjectType,
    game_version: &str,
    loader: Option<CurseForgeModLoader>,
    channel: crate::state::ReleaseChannel,
) -> crate::Result<CurseForgeFile> {
    let mod_loader_type = if project_type == ProjectType::Mod {
        Some(loader.ok_or_else(|| CurseForgeError::NoCompatibleFile {
            mod_id,
            game_version: game_version.to_string(),
        })?)
    } else {
        None
    };
    let mut index = 0u32;
    let mut fallback = None;
    loop {
        let page = client
            .get_mod_files(
                mod_id,
                &CurseForgeFilesQuery {
                    game_version: Some(game_version.to_string()),
                    mod_loader_type,
                    index,
                    page_size: 50,
                },
            )
            .await?;
        let mut candidates = page
            .data
            .iter()
            .filter(|file| {
                file.mod_id == mod_id
                    && file.is_available()
                    && file.is_server_pack != Some(true)
            })
            .collect::<Vec<_>>();
        candidates
            .sort_by_key(|file| std::cmp::Reverse((&file.file_date, file.id)));
        let limit = match channel {
            crate::state::ReleaseChannel::Release => 1,
            crate::state::ReleaseChannel::Beta => 2,
            crate::state::ReleaseChannel::Alpha => 3,
        };
        if let Some(file) = candidates
            .iter()
            .find(|file| (1..=limit).contains(&file.release_type))
        {
            return Ok((**file).clone());
        }
        if fallback.is_none() {
            fallback = candidates.first().map(|file| (**file).clone());
        }
        let count = page.data.len() as u32;
        let next_index = index.saturating_add(count);
        if count == 0
            || count < 50
            || next_index == index
            || (page.pagination.total_count > 0
                && next_index >= page.pagination.total_count)
        {
            if let Some(file) = fallback {
                return Ok(file);
            }
            return Err(CurseForgeError::NoCompatibleFile {
                mod_id,
                game_version: game_version.to_string(),
            }
            .into());
        }
        index = next_index;
    }
}

pub(super) fn curseforge_loader(
    loader: ModLoader,
) -> Option<CurseForgeModLoader> {
    match loader {
        ModLoader::Forge => Some(CurseForgeModLoader::Forge),
        ModLoader::Fabric => Some(CurseForgeModLoader::Fabric),
        ModLoader::Quilt => Some(CurseForgeModLoader::Quilt),
        ModLoader::NeoForge => Some(CurseForgeModLoader::NeoForge),
        ModLoader::Vanilla => None,
    }
}
