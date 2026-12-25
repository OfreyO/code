//! Theseus directory information
pub(crate) mod move_app_directory;
use crate::ErrorKind;
use crate::state::{Settings, State};
use crate::util::fetch::IoSemaphore;
use anyhow::Context;
use std::path::PathBuf;
use tokio::fs;

pub const CACHES_FOLDER_NAME: &str = "caches";
pub const LAUNCHER_LOGS_FOLDER_NAME: &str = "launcher_logs";
pub const INSTANCES_FOLDER_NAME: &str = "profiles";
pub const INSTANCE_DATA_FOLDER_NAME: &str = "instance-data";
pub const METADATA_FOLDER_NAME: &str = "meta";
pub const SYNCED_OPTIONS_FOLDER_NAME: &str = "synced-options";
pub const STORE_FOLDER_NAME: &str = "store";

pub(super) const OFFICIAL_APP_IDENTIFIER: &str = "ModrinthApp";
const FORK_APP_IDENTIFIER: &str = "CursedrinthApp";

#[derive(Clone, Debug)]
pub struct DirectoryInfo {
    pub settings_dir: PathBuf, // Base settings directory- app database
    pub config_dir: PathBuf, // Base config directory- instances, minecraft downloads, etc. Changeable as a setting.
    pub app_identifier: String,
}

impl DirectoryInfo {
    pub fn global_handle_if_ready() -> Option<Self> {
        State::get_if_initialized().map(|state| state.directories.clone())
    }

    pub fn get_initial_settings_dir(&self) -> Option<PathBuf> {
        Self::initial_settings_dir_path(&self.app_identifier)
    }

    // Get the settings directory
    // init() is not needed for this function
    pub fn initial_settings_dir_path(app_identifier: &str) -> Option<PathBuf> {
        let identifier =
            if app_identifier.eq_ignore_ascii_case(OFFICIAL_APP_IDENTIFIER) {
                FORK_APP_IDENTIFIER
            } else {
                app_identifier
            };
        let path = dirs::data_dir()?.join(identifier);
        Self::ensure_separate_directory(&path).ok()?;
        Some(path)
    }

    pub(crate) fn ensure_separate_directory(
        path: &std::path::Path,
    ) -> crate::Result<()> {
        let official = dirs::data_dir()
            .ok_or_else(|| ErrorKind::FSError("Missing data directory".into()))?
            .join(OFFICIAL_APP_IDENTIFIER);
        Self::check_directory_overlap(path, &official)
    }

    fn check_directory_overlap(
        path: &std::path::Path,
        official: &std::path::Path,
    ) -> crate::Result<()> {
        if path.starts_with(official) || official.starts_with(path) {
            return Err(ErrorKind::FSError(
                "Curserinth cannot share the Modrinth data directory".into(),
            )
            .into());
        }
        if !official.try_exists()? {
            return Ok(());
        }
        let official = official.canonicalize()?;
        for ancestor in path.ancestors() {
            if ancestor.try_exists()? {
                let resolved = ancestor.canonicalize()?;
                if resolved.starts_with(&official)
                    || (ancestor == path && official.starts_with(&resolved))
                {
                    return Err(ErrorKind::FSError(
                        "Curserinth cannot share the Modrinth data directory"
                            .into(),
                    )
                    .into());
                }
                break;
            }
        }
        Ok(())
    }

    /// Get all paths needed for Theseus to operate properly
    #[tracing::instrument]
    pub async fn init(
        config_dir: Option<String>,
        app_identifier: &str,
    ) -> crate::Result<Self> {
        let settings_dir = Self::initial_settings_dir_path(app_identifier)
            .ok_or(ErrorKind::FSError(
                "could not find valid settings dir".to_string(),
            ))?;

        fs::create_dir_all(&settings_dir)
            .await
            .context(ErrorKind::FSError(
                "error creating Theseus config directory".to_string(),
            ))?;

        let config_dir =
            config_dir.map_or_else(|| settings_dir.clone(), PathBuf::from);

        Ok(Self {
            settings_dir,
            config_dir,
            app_identifier: app_identifier.to_owned(),
        })
    }

    pub fn store_dir(&self) -> PathBuf {
        self.config_dir.join(STORE_FOLDER_NAME)
    }

    pub fn content_store_dir(&self) -> PathBuf {
        self.store_dir().join("content")
    }

    pub fn store_staging_dir(&self) -> PathBuf {
        self.store_dir().join("staging")
    }

    /// Get the Minecraft instance metadata directory
    #[inline]
    pub fn metadata_dir(&self) -> PathBuf {
        self.config_dir.join(METADATA_FOLDER_NAME)
    }

    pub fn install_backups_dir(&self) -> PathBuf {
        self.metadata_dir().join("install_job_backups")
    }

    /// Get the Minecraft java versions metadata directory
    #[inline]
    pub fn java_versions_dir(&self) -> PathBuf {
        self.metadata_dir().join("java_versions")
    }

    /// Get the Minecraft versions metadata directory
    #[inline]
    pub fn versions_dir(&self) -> PathBuf {
        self.metadata_dir().join("versions")
    }

    /// Get the metadata directory for a given version
    #[inline]
    pub fn version_dir(&self, version: &str) -> PathBuf {
        self.versions_dir().join(version)
    }

    /// Get the Minecraft libraries metadata directory
    #[inline]
    pub fn libraries_dir(&self) -> PathBuf {
        self.metadata_dir().join("libraries")
    }

    /// Get the Minecraft assets metadata directory
    #[inline]
    pub fn assets_dir(&self) -> PathBuf {
        self.metadata_dir().join("assets")
    }

    /// Get the assets index directory
    #[inline]
    pub fn assets_index_dir(&self) -> PathBuf {
        self.assets_dir().join("indexes")
    }

    /// Get the assets objects directory
    #[inline]
    pub fn objects_dir(&self) -> PathBuf {
        self.assets_dir().join("objects")
    }

    /// Get the directory for a specific object
    #[inline]
    pub fn object_dir(&self, hash: &str) -> PathBuf {
        self.objects_dir().join(&hash[..2]).join(hash)
    }

    /// Get the Minecraft log config's directory
    #[inline]
    pub fn log_configs_dir(&self) -> PathBuf {
        self.metadata_dir().join("log_configs")
    }

    /// Get the Minecraft legacy assets metadata directory
    #[inline]
    pub fn legacy_assets_dir(&self) -> PathBuf {
        self.metadata_dir().join("resources")
    }

    /// Get the Minecraft legacy assets metadata directory
    #[inline]
    pub fn natives_dir(&self) -> PathBuf {
        self.metadata_dir().join("natives")
    }

    /// Get the natives directory for a version of Minecraft
    #[inline]
    pub fn version_natives_dir(&self, version: &str) -> PathBuf {
        self.natives_dir().join(version)
    }

    /// Get the directory containing instance icons
    #[inline]
    pub fn icon_dir(&self) -> PathBuf {
        self.config_dir.join("icons")
    }

    /// Get the instances directory
    #[inline]
    pub fn instances_dir(&self) -> PathBuf {
        self.config_dir.join(INSTANCES_FOLDER_NAME)
    }

    /// Get the directory for files that are used to launch the game, such as JARs. This
    /// must not be modifiable by sandboxed instances.
    #[inline]
    pub fn launcher_files_dir(&self) -> PathBuf {
        self.metadata_dir().join("launcher-files")
    }

    /// Get the persistent directory shared by sandboxed instances.
    ///
    /// This must not be used by the launcher, since anything in it can be tampered
    /// with by the game.
    #[inline]
    pub fn instance_data_dir(&self) -> PathBuf {
        self.config_dir.join(INSTANCE_DATA_FOLDER_NAME)
    }

    #[inline]
    pub fn synced_options_dir(&self) -> PathBuf {
        self.config_dir.join(SYNCED_OPTIONS_FOLDER_NAME)
    }

    /// Gets the logs dir for a given instance path
    #[inline]
    pub fn instance_logs_dir(&self, instance_path: &str) -> PathBuf {
        self.instances_dir().join(instance_path).join("logs")
    }

    /// Gets the crash reports dir for a given instance path
    #[inline]
    pub fn crash_reports_dir(&self, instance_path: &str) -> PathBuf {
        self.instances_dir()
            .join(instance_path)
            .join("crash-reports")
    }

    #[inline]
    pub fn launcher_logs_dir(&self) -> Option<PathBuf> {
        self.get_initial_settings_dir()
            .map(|d| d.join(LAUNCHER_LOGS_FOLDER_NAME))
    }

    #[inline]
    pub fn launcher_logs_dir_path(app_identifier: &str) -> Option<PathBuf> {
        Self::initial_settings_dir_path(app_identifier)
            .map(|d| d.join(LAUNCHER_LOGS_FOLDER_NAME))
    }

    /// Get the cache directory for Theseus
    #[inline]
    pub fn caches_dir(&self) -> PathBuf {
        self.config_dir.join(CACHES_FOLDER_NAME)
    }

    #[tracing::instrument(skip(settings, pool, _io_semaphore))]
    pub async fn move_launcher_directory(
        settings: &mut Settings,
        pool: &sqlx::SqlitePool,
        _io_semaphore: &IoSemaphore,
        app_identifier: &str,
    ) -> crate::Result<()> {
        Self::try_move_launcher_directory(settings, pool, app_identifier)
            .await
            .context(ErrorKind::DirectoryMoveFailed)
    }

    /// A clone of the official data directory contains absolute paths pointing
    /// at the official launcher. Rebase them before the directory move logic
    /// gets a chance to treat that directory as a user-selected destination.
    pub async fn rebase_cloned_launcher_directory(
        settings: &mut Settings,
        pool: &sqlx::SqlitePool,
        app_identifier: &str,
    ) -> crate::Result<()> {
        if app_identifier != FORK_APP_IDENTIFIER {
            return Ok(());
        }

        let Some(initial) = Self::initial_settings_dir_path(app_identifier)
        else {
            return Ok(());
        };
        let Some(parent) = initial.parent() else {
            return Ok(());
        };
        let legacy = parent.join(OFFICIAL_APP_IDENTIFIER);
        let matches_legacy = |value: &Option<String>| {
            value.as_deref().is_some_and(|path| {
                PathBuf::from(path).components().eq(legacy.components())
            })
        };
        if !matches_legacy(&settings.custom_dir)
            && !matches_legacy(&settings.prev_custom_dir)
        {
            return Ok(());
        }

        let legacy = legacy.to_string_lossy().into_owned();
        let replacement = initial.to_string_lossy().into_owned();
        if legacy == replacement {
            return Ok(());
        }

        let escaped_legacy = legacy.replace('\\', "\\\\");
        let escaped_replacement = replacement.replace('\\', "\\\\");
        let forward_legacy = legacy.replace('\\', "/");
        let forward_replacement = replacement.replace('\\', "/");
        let double_forward_legacy = legacy.replace('\\', "//");
        let double_forward_replacement = replacement.replace('\\', "//");

        let mut transaction = pool.begin().await?;
        // These are the tables written by the launcher that persist absolute
        // config, cache, metadata, instance, install job, or synced-option paths.
        for table in [
            "settings",
            "java_versions",
            "cache",
            "instances",
            "install_jobs",
            "game_option_locale_origins",
        ] {
            let columns: Vec<String> =
                sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
                    .bind(table)
                    .fetch_all(&mut *transaction)
                    .await?;

            for column in columns {
                let table = table.replace('"', "\"\"");
                let column = column.replace('"', "\"\"");
                let statement = format!(
                    r#"UPDATE "{table}" SET "{column}" = REPLACE(REPLACE(REPLACE(REPLACE(CAST("{column}" AS TEXT), ?, ?), ?, ?), ?, ?), ?, ?) WHERE typeof("{column}") = 'text' AND (instr("{column}", ?) > 0 OR instr("{column}", ?) > 0 OR instr("{column}", ?) > 0 OR instr("{column}", ?) > 0)"#
                );
                // Table and column identifiers come from the fixed table list
                // above and the schema itself; both are quoted as identifiers.
                sqlx::query(sqlx::AssertSqlSafe(statement))
                    .bind(&legacy)
                    .bind(&replacement)
                    .bind(&escaped_legacy)
                    .bind(&escaped_replacement)
                    .bind(&forward_legacy)
                    .bind(&forward_replacement)
                    .bind(&double_forward_legacy)
                    .bind(&double_forward_replacement)
                    .bind(&legacy)
                    .bind(&escaped_legacy)
                    .bind(&forward_legacy)
                    .bind(&double_forward_legacy)
                    .execute(&mut *transaction)
                    .await?;
            }
        }
        transaction.commit().await?;

        let rebase = |value: Option<String>| {
            value.map(|path| {
                if PathBuf::from(&path)
                    .components()
                    .eq(PathBuf::from(&legacy).components())
                {
                    replacement.clone()
                } else {
                    path.replace(&legacy, &replacement)
                }
            })
        };
        settings.custom_dir = rebase(settings.custom_dir.take());
        settings.prev_custom_dir = rebase(settings.prev_custom_dir.take());
        tracing::info!("Rebased cloned launcher data paths to {}", replacement);
        Ok(())
    }

    async fn try_move_launcher_directory(
        settings: &mut Settings,
        pool: &sqlx::SqlitePool,
        app_identifier: &str,
    ) -> crate::Result<()> {
        let initial = DirectoryInfo::initial_settings_dir_path(app_identifier)
            .ok_or(ErrorKind::FSError(
                "could not find the app directory".to_string(),
            ))?;
        let destination = settings
            .custom_dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| initial.clone());
        let previous = settings.prev_custom_dir.as_ref().map(PathBuf::from);
        let previous_root = match &previous {
            Some(previous) => Some(fs::canonicalize(previous).await?),
            None => None,
        };
        Self::ensure_separate_directory(&destination)?;
        fs::create_dir_all(&destination).await?;
        let destination_root = fs::canonicalize(&destination).await?;
        let moving = previous_root
            .as_ref()
            .is_some_and(|root| root != &destination_root);
        let pending_move =
            super::content_store::setting(pool, "store_directory_move")
                .await?
                .filter(|checkpoint| !checkpoint.is_empty())
                .map(|checkpoint| {
                    serde_json::from_str::<(PathBuf, PathBuf)>(&checkpoint)
                })
                .transpose()?;
        let settings_root = fs::canonicalize(&initial).await?;
        let mut locked_roots = std::collections::HashSet::from([settings_root]);
        let mut move_locks = Vec::new();
        let pending_roots = pending_move
            .as_ref()
            .into_iter()
            .flat_map(|(from, to)| [from, to]);
        for root in previous
            .iter()
            .chain(std::iter::once(&destination))
            .chain(pending_roots)
        {
            Self::ensure_separate_directory(root)?;
            let root = fs::canonicalize(root).await?;
            if locked_roots.insert(root.clone()) {
                move_locks.push(
                    super::content_store::ContentStore::lock_process(&root)
                        .await?,
                );
            }
        }
        if let Some(previous) = &previous
            && moving
        {
            move_app_directory::move_app_directory(
                previous,
                &destination,
                pool,
            )
            .await?;
        }
        if !moving {
            move_app_directory::resume_completed_move(&destination, pool)
                .await?;
        }
        settings.custom_dir = Some(destination.to_string_lossy().into_owned());
        settings.prev_custom_dir.clone_from(&settings.custom_dir);
        settings.update(pool).await?;
        if let Some(previous) = &previous
            && moving
        {
            move_app_directory::finish_app_directory_move(
                previous,
                &destination,
                pool,
            )
            .await?;
        }
        drop(move_locks);
        Ok(())
    }
}

#[cfg(test)]
mod isolation_tests {
    use super::*;

    #[test]
    fn reject_official_data_and_allow_sibling() {
        let base = tempfile::tempdir().unwrap();
        let official = base.path().join(OFFICIAL_APP_IDENTIFIER);
        let check = |path: &std::path::Path| {
            DirectoryInfo::check_directory_overlap(path, &official)
        };
        assert!(check(&official).is_err());
        std::fs::create_dir(&official).unwrap();
        assert!(check(&official.join("profiles")).is_err());
        assert!(check(base.path()).is_err());
        assert!(check(&base.path().join(FORK_APP_IDENTIFIER)).is_ok());
        assert!(
            check(&official.join("..").join(OFFICIAL_APP_IDENTIFIER)).is_err()
        );
    }
}
