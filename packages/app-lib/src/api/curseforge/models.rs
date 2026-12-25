use serde::{Deserialize, Serialize};

use crate::state::ProjectType;

use super::error::CurseForgeManualDownloadRequired;

pub const CURSEFORGE_MINECRAFT_GAME_ID: u64 = 432;
pub const CURSEFORGE_MOD_CLASS_ID: u64 = 6;
pub const CURSEFORGE_RESOURCE_PACK_CLASS_ID: u64 = 12;
pub const CURSEFORGE_SHADER_PACK_CLASS_ID: u64 = 6552;
pub const CURSEFORGE_DATA_PACK_CLASS_ID: u64 = 6945;
pub const CURSEFORGE_MODPACK_CLASS_ID: u64 = 4471;
pub const CURSEFORGE_REQUIRED_DEPENDENCY: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CurseForgeContentType {
    Mod,
    Modpack,
    ResourcePack,
    DataPack,
    ShaderPack,
}

impl CurseForgeContentType {
    pub fn class_id(self) -> u64 {
        match self {
            Self::Mod => CURSEFORGE_MOD_CLASS_ID,
            Self::Modpack => CURSEFORGE_MODPACK_CLASS_ID,
            Self::ResourcePack => CURSEFORGE_RESOURCE_PACK_CLASS_ID,
            Self::DataPack => CURSEFORGE_DATA_PACK_CLASS_ID,
            Self::ShaderPack => CURSEFORGE_SHADER_PACK_CLASS_ID,
        }
    }
}

pub fn curseforge_class_id(project_type: ProjectType) -> u64 {
    match project_type {
        ProjectType::Mod => CURSEFORGE_MOD_CLASS_ID,
        ProjectType::ResourcePack => CURSEFORGE_RESOURCE_PACK_CLASS_ID,
        ProjectType::ShaderPack => CURSEFORGE_SHADER_PACK_CLASS_ID,
        ProjectType::DataPack => CURSEFORGE_DATA_PACK_CLASS_ID,
    }
}

pub fn curseforge_project_type(class_id: u64) -> Option<ProjectType> {
    match class_id {
        CURSEFORGE_MOD_CLASS_ID => Some(ProjectType::Mod),
        CURSEFORGE_RESOURCE_PACK_CLASS_ID => Some(ProjectType::ResourcePack),
        CURSEFORGE_SHADER_PACK_CLASS_ID => Some(ProjectType::ShaderPack),
        CURSEFORGE_DATA_PACK_CLASS_ID => Some(ProjectType::DataPack),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "u32", try_from = "u32")]
#[repr(u32)]
pub enum CurseForgeModLoader {
    Forge = 1,
    Fabric = 4,
    Quilt = 5,
    NeoForge = 6,
}

impl From<CurseForgeModLoader> for u32 {
    fn from(loader: CurseForgeModLoader) -> Self {
        loader as Self
    }
}

impl TryFrom<u32> for CurseForgeModLoader {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Forge),
            4 => Ok(Self::Fabric),
            5 => Ok(Self::Quilt),
            6 => Ok(Self::NeoForge),
            other => Err(format!("unsupported CurseForge mod loader: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "u32", try_from = "u32")]
#[repr(u32)]
pub enum CurseForgeSortField {
    Featured = 1,
    Popularity = 2,
    LastUpdated = 3,
    Name = 4,
    Author = 5,
    TotalDownloads = 6,
    Category = 7,
    GameVersion = 8,
    EarlyAccess = 9,
    FeaturedReleased = 10,
    ReleasedDate = 11,
    Rating = 12,
}

impl From<CurseForgeSortField> for u32 {
    fn from(field: CurseForgeSortField) -> Self {
        field as Self
    }
}

impl TryFrom<u32> for CurseForgeSortField {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Featured),
            2 => Ok(Self::Popularity),
            3 => Ok(Self::LastUpdated),
            4 => Ok(Self::Name),
            5 => Ok(Self::Author),
            6 => Ok(Self::TotalDownloads),
            7 => Ok(Self::Category),
            8 => Ok(Self::GameVersion),
            9 => Ok(Self::EarlyAccess),
            10 => Ok(Self::FeaturedReleased),
            11 => Ok(Self::ReleasedDate),
            12 => Ok(Self::Rating),
            other => Err(format!("unsupported CurseForge sort field: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CurseForgeSortOrder {
    Asc,
    Desc,
}

impl CurseForgeSortOrder {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeCategory {
    pub id: u64,
    #[serde(default)]
    pub class_id: Option<i32>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub parent_category_id: Option<i32>,
    #[serde(default)]
    pub display_index: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeMod {
    pub id: u64,
    #[serde(default)]
    pub game_id: u64,
    #[serde(default)]
    pub class_id: u64,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub download_count: u64,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub allow_mod_distribution: Option<bool>,
    #[serde(default)]
    pub is_available: Option<bool>,
    #[serde(default)]
    pub date_modified: Option<String>,
    #[serde(default)]
    pub date_released: Option<String>,
    #[serde(default)]
    pub links: CurseForgeModLinks,
    #[serde(default)]
    pub authors: Vec<CurseForgeAuthor>,
    #[serde(default)]
    pub logo: Option<CurseForgeModAsset>,
    #[serde(default)]
    pub latest_files_indexes: Vec<CurseForgeFileIndex>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeModLinks {
    #[serde(default)]
    pub website_url: Option<String>,
    #[serde(default)]
    pub wiki_url: Option<String>,
    #[serde(default)]
    pub issues_url: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeAuthor {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeModAsset {
    pub id: u64,
    #[serde(default)]
    pub mod_id: Option<u64>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub thumbnail_url: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeFileIndex {
    pub game_version: String,
    pub file_id: u64,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub release_type: u32,
    #[serde(default)]
    pub mod_loader: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeFile {
    pub id: u64,
    #[serde(default)]
    pub mod_id: u64,
    #[serde(default)]
    pub is_available: Option<bool>,
    #[serde(default)]
    pub display_name: String,
    pub file_name: String,
    #[serde(default)]
    pub release_type: u32,
    #[serde(default)]
    pub file_status: u32,
    #[serde(default)]
    pub file_date: Option<String>,
    #[serde(default)]
    pub file_length: u64,
    #[serde(default)]
    pub download_count: u64,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(default)]
    pub game_versions: Vec<String>,
    #[serde(default)]
    pub sortable_game_versions: Vec<CurseForgeSortableGameVersion>,
    #[serde(default)]
    pub dependencies: Vec<CurseForgeFileDependency>,
    #[serde(default)]
    pub hashes: Vec<CurseForgeFileHash>,
    #[serde(default)]
    pub alternate_file_id: Option<u64>,
    #[serde(default)]
    pub is_server_pack: Option<bool>,
    #[serde(default)]
    pub file_fingerprint: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeSortableGameVersion {
    pub game_version_name: String,
    #[serde(default)]
    pub game_version_padded: Option<String>,
    #[serde(default)]
    pub game_version: Option<String>,
    #[serde(default)]
    pub game_version_release_date: Option<String>,
    #[serde(default)]
    pub game_version_type_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeFileDependency {
    pub mod_id: u64,
    pub relation_type: u32,
    #[serde(default)]
    pub file_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeFileHash {
    pub value: String,
    /// 1 = SHA-1, 2 = MD5.
    pub algo: u32,
}

impl CurseForgeFile {
    pub fn sha1(&self) -> Option<&str> {
        self.hashes
            .iter()
            .find(|hash| hash.algo == 1)
            .map(|hash| hash.value.as_str())
    }

    pub fn md5(&self) -> Option<&str> {
        self.hashes
            .iter()
            .find(|hash| hash.algo == 2)
            .map(|hash| hash.value.as_str())
    }

    pub fn is_available(&self) -> bool {
        self.is_available.unwrap_or(true)
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgePagination {
    #[serde(default)]
    pub index: u32,
    #[serde(default)]
    pub page_size: u32,
    #[serde(default)]
    pub result_count: u32,
    #[serde(default)]
    pub total_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgePage<T> {
    pub data: Vec<T>,
    #[serde(default)]
    pub pagination: CurseForgePagination,
}

pub type CurseForgeSearchResponse = CurseForgePage<CurseForgeMod>;
pub type CurseForgeFilesResponse = CurseForgePage<CurseForgeFile>;

fn default_page_size() -> u32 {
    20
}

fn default_project_type() -> CurseForgeContentType {
    CurseForgeContentType::Mod
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeSearchQuery {
    #[serde(default = "default_project_type")]
    pub project_type: CurseForgeContentType,
    #[serde(default)]
    pub search_filter: Option<String>,
    #[serde(default)]
    pub game_version: Option<String>,
    #[serde(default)]
    pub mod_loader_type: Option<CurseForgeModLoader>,
    #[serde(default)]
    pub category_ids: Vec<u64>,
    #[serde(default)]
    pub sort_field: Option<CurseForgeSortField>,
    #[serde(default)]
    pub sort_order: Option<CurseForgeSortOrder>,
    #[serde(default)]
    pub index: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

impl Default for CurseForgeSearchQuery {
    fn default() -> Self {
        Self {
            project_type: CurseForgeContentType::Mod,
            search_filter: None,
            game_version: None,
            mod_loader_type: None,
            category_ids: Vec::new(),
            sort_field: None,
            sort_order: None,
            index: 0,
            page_size: default_page_size(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeFilesQuery {
    #[serde(default)]
    pub game_version: Option<String>,
    #[serde(default)]
    pub mod_loader_type: Option<CurseForgeModLoader>,
    #[serde(default)]
    pub index: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

impl Default for CurseForgeFilesQuery {
    fn default() -> Self {
        Self {
            game_version: None,
            mod_loader_type: None,
            index: 0,
            page_size: default_page_size(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeInstalledFile {
    pub mod_id: u64,
    pub file_id: u64,
    pub mod_name: String,
    pub file_name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeInstallResult {
    pub installed: Vec<CurseForgeInstalledFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurseForgeInstalledModpack {
    pub instance_id: String,
    pub name: String,
    pub version: String,
    pub game_version: String,
    pub loader: crate::state::ModLoader,
    pub loader_version: Option<String>,
    pub installed: Vec<CurseForgeInstalledFile>,
    pub manual_downloads: Vec<CurseForgeManualDownloadRequired>,
    pub skipped_optional: usize,
}
