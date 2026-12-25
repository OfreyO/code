use super::{
    CurseForgeClient, CurseForgeFile, CurseForgeMod,
    install::{curseforge_loader, latest_compatible_file},
};
use crate::state::{
    ContentItem, ContentItemOwner, ContentItemProject, ContentItemVersion,
    License, OwnerType, State,
    instances::{InstanceMetadata, get_instance},
};
use futures::{StreamExt, stream};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
struct Details {
    name: String,
    slug: String,
    icon: Option<String>,
    author: String,
    version: String,
    date: Option<String>,
}

pub(super) async fn remember(
    pool: &sqlx::SqlitePool,
    hash: &str,
    project: &CurseForgeMod,
    file: &CurseForgeFile,
) -> crate::Result<()> {
    let details = Details {
        name: project.name.clone(),
        slug: project.slug.clone(),
        icon: project.logo.as_ref().and_then(|logo| {
            logo.thumbnail_url.clone().or_else(|| logo.url.clone())
        }),
        author: project
            .authors
            .iter()
            .map(|a| a.name.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        version: if file.display_name.trim().is_empty() {
            file.file_name.clone()
        } else {
            file.display_name.clone()
        },
        date: file.file_date.clone(),
    };
    sqlx::query("INSERT INTO curseforge_files(sha1,mod_id,file_id,details) VALUES(?,?,?,?) ON CONFLICT(sha1) DO UPDATE SET mod_id=excluded.mod_id,file_id=excluded.file_id,details=excluded.details")
        .bind(hash).bind(project.id as i64).bind(file.id as i64).bind(serde_json::to_string(&details)?).execute(pool).await?;
    Ok(())
}

fn target(instance: &InstanceMetadata) -> String {
    format!(
        "{}:{}:{}",
        instance.applied_content_set.game_version,
        instance.applied_content_set.loader.as_str(),
        instance.instance.update_channel.key()
    )
}

pub(crate) async fn decorate(
    instance_id: &str,
    items: &mut [ContentItem],
    state: &State,
) -> crate::Result<()> {
    let Some(instance) = get_instance(instance_id, &state.pool).await? else {
        return Ok(());
    };
    let rows = sqlx::query_as::<_,(String,i64,i64,String,Option<i64>)>(
        "SELECT f.sha1,f.mod_id,f.file_id,f.details,u.file_id FROM curseforge_files f
         LEFT JOIN curseforge_updates u ON f.sha1=u.sha1 AND u.target=?
         WHERE f.sha1 IN (SELECT sha1 FROM instance_files WHERE instance_id=? AND missing=0)")
        .bind(target(&instance)).bind(&instance.instance.id).fetch_all(&state.pool).await?;
    let by_hash: HashMap<_, _> =
        rows.iter().map(|row| (row.0.as_str(), row)).collect();
    for item in items {
        let Some(&(_, mod_id, file_id, ref json, update)) =
            by_hash.get(item.id.as_str()).copied()
        else {
            continue;
        };
        let Ok(details) = serde_json::from_str::<Details>(json) else {
            continue;
        };
        item.project = Some(ContentItemProject {
            id: format!("cf:{mod_id}"),
            slug: Some(details.slug),
            title: details.name,
            icon_url: details.icon,
            license: License {
                id: "LicenseRef-Unknown".into(),
                name: "Unknown".into(),
                url: None,
            },
            categories: vec![],
            additional_categories: vec![],
        });
        item.version = Some(ContentItemVersion {
            id: format!("cf:{file_id}"),
            version_number: details.version,
            file_name: item.file_name.clone(),
            date_published: details.date,
        });
        item.owner = Some(ContentItemOwner {
            id: format!("cf:{mod_id}"),
            name: details.author,
            avatar_url: None,
            owner_type: OwnerType::User,
        });
        item.update_version_id = update.map(|id| format!("cf:{id}"));
        item.has_update = update.is_some();
    }
    Ok(())
}

async fn fingerprint(
    state: &State,
    instance: &InstanceMetadata,
    item: &ContentItem,
) -> crate::Result<u32> {
    if let Some(id) = sqlx::query_scalar::<_, i64>(
        "SELECT fingerprint FROM curseforge_fingerprints WHERE sha1=?",
    )
    .bind(&item.id)
    .fetch_optional(&state.pool)
    .await?
    {
        return Ok(id as u32);
    }
    let relative = if item.enabled {
        item.file_path.clone()
    } else {
        format!("{}.disabled", item.file_path.trim_end_matches(".disabled"))
    };
    let path = state
        .content_store
        .instance_path(&instance.instance.path, &relative)
        .await?;
    let id = tokio::task::spawn_blocking(move || -> std::io::Result<u32> {
        let mut data = std::fs::read(path)?;
        data.retain(|byte| !matches!(byte, 9 | 10 | 13 | 32));
        Ok(murmur2::murmur2(&data, 1))
    })
    .await??;
    sqlx::query("INSERT OR IGNORE INTO curseforge_fingerprints(sha1,fingerprint) VALUES(?,?)").bind(&item.id).bind(i64::from(id)).execute(&state.pool).await?;
    Ok(id)
}

async fn identify(
    client: &CurseForgeClient,
    instance: &InstanceMetadata,
    items: &[ContentItem],
    state: &State,
) -> crate::Result<()> {
    let mut hashes = HashMap::new();
    for item in items.iter().filter(|item| {
        item.project.is_none() && item.size <= 256 * 1024 * 1024 && !item.locked
    }) {
        if let Ok(id) = fingerprint(state, instance, item).await {
            hashes.insert(item.id.as_str(), id);
        }
    }
    let ids = hashes.values().copied().collect::<Vec<_>>();
    for batch in ids.chunks(100) {
        let matches = client.fingerprint_matches(batch).await?;
        let hashes = &hashes;
        stream::iter(matches)
            .for_each_concurrent(4, |file| async move {
                let Some(hash) = file.sha1() else { return };
                if !hashes.contains_key(hash) {
                    return;
                }
                if let Ok(project) = client.get_mod(file.mod_id).await
                    && let Err(err) =
                        remember(&state.pool, hash, &project, &file).await
                {
                    tracing::warn!(%err,"Could not save CurseForge metadata");
                }
            })
            .await;
    }
    Ok(())
}

pub(crate) async fn refresh(
    instance_id: &str,
    state: &State,
) -> crate::Result<()> {
    let Ok(client) = CurseForgeClient::from_state(state).await else {
        return Ok(());
    };
    let Some(instance) = get_instance(instance_id, &state.pool).await? else {
        return Ok(());
    };
    let mut items =
        crate::state::list_indexed_content(instance_id, None, state).await?;
    decorate(instance_id, &mut items, state).await?;
    if items.iter().any(|item| item.project.is_none()) {
        if let Err(err) = identify(&client, &instance, &items, state).await {
            tracing::warn!(%err,"Could not identify local CurseForge files");
        }
        decorate(instance_id, &mut items, state).await?;
    }
    let target = target(&instance);
    stream::iter(items.iter().filter(|item| !item.locked))
        .for_each_concurrent(4, |item| async {
            if let Err(err) =
                check_update(&client, &instance, item, &target, state).await
            {
                tracing::warn!(%err, "Could not check CurseForge update");
            }
        })
        .await;
    Ok(())
}

async fn check_update(
    client: &CurseForgeClient,
    instance: &InstanceMetadata,
    item: &ContentItem,
    target: &str,
    state: &State,
) -> crate::Result<()> {
    let Some(project) = item
        .project
        .as_ref()
        .and_then(|p| p.id.strip_prefix("cf:"))
        .and_then(|id| id.parse::<u64>().ok())
    else {
        return Ok(());
    };
    let Some(current) = &item.version else {
        return Ok(());
    };
    let set = &instance.applied_content_set;
    let latest = latest_compatible_file(
        client,
        project,
        item.project_type,
        &set.game_version,
        curseforge_loader(set.loader),
        instance.instance.update_channel,
    )
    .await?;
    if current.id != format!("cf:{}", latest.id)
        && latest.file_date > current.date_published
    {
        sqlx::query("INSERT OR REPLACE INTO curseforge_updates(sha1,target,file_id) VALUES(?,?,?)")
            .bind(&item.id).bind(target).bind(latest.id as i64).execute(&state.pool).await?;
    } else {
        sqlx::query("DELETE FROM curseforge_updates WHERE sha1=? AND target=?")
            .bind(&item.id)
            .bind(target)
            .execute(&state.pool)
            .await?;
    }
    Ok(())
}

#[cfg(all(test, not(feature = "tauri")))]
mod tests {
    use super::*;
    use crate::state::instances::{
        CreateInstance, InstanceLink, commands::toggle_disable_project,
        create_instance,
    };
    #[tokio::test]
    #[ignore = "live API test; run separately with CURSEFORGE_API_KEY"]
    async fn curseforge_upgrade_roundtrip() -> crate::Result<()> {
        crate::install_crypto_provider();
        let dir = tempfile::tempdir()?;
        crate::EventState::init().await?;
        State::init(dir.path().to_string_lossy().into_owned()).await?;
        let state = State::get().await?;
        assert_eq!(state.directories.settings_dir, dir.path());
        let instance = create_instance(
            CreateInstance {
                name: "Test CurseForge".into(),
                path: None,
                game_version: "1.21.1".into(),
                loader: crate::state::ModLoader::NeoForge,
                loader_version: None,
                icon_path: None,
                icon_config: None,
                link: InstanceLink::Unmanaged,
            },
            &state,
        )
        .await?;
        let id = &instance.id;
        let project = 227639;
        let old = 7791610;
        let result =
            crate::curseforge::install_mod(id, project, Some(old)).await?;
        let old_path = &result.installed.last().unwrap().path;
        sqlx::query("DELETE FROM curseforge_files")
            .execute(&state.pool)
            .await?;
        refresh(id, &state).await?;
        let items = crate::instance::get_content_items(id, None).await?;
        let item = items.iter().find(|i| i.file_path == *old_path).unwrap();
        assert_eq!(item.project.as_ref().unwrap().id, "cf:227639");
        assert!(!item.owner.as_ref().unwrap().name.is_empty());
        assert_eq!(item.version.as_ref().unwrap().id, "cf:7791610");
        let latest = item.update_version_id.clone().expect("newer file");
        toggle_disable_project(id, old_path, Some(false), &state).await?;
        crate::curseforge::install_mod(id, project, None).await?;
        refresh(id, &state).await?;
        let items = crate::instance::get_content_items(id, None).await?;
        let matches = items
            .iter()
            .filter(|i| i.project.as_ref().is_some_and(|p| p.id == "cf:227639"))
            .collect::<Vec<_>>();
        assert_eq!(matches.len(), 1);
        let item = matches[0];
        assert_eq!(item.version.as_ref().unwrap().id, latest);
        assert!(!item.enabled && !item.has_update);
        assert_ne!(item.file_path, *old_path);
        assert!(
            !state
                .directories
                .instances_dir()
                .join(&instance.path)
                .join(format!("{old_path}.disabled"))
                .exists()
        );
        println!(
            "Verified Twilight Forest: cf:{old} -> {latest}, author {}, version {}, disabled preserved",
            item.owner.as_ref().unwrap().name,
            item.version.as_ref().unwrap().version_number
        );
        Ok(())
    }
}
