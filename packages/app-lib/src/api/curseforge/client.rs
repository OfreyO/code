use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::error::{CurseForgeError, CurseForgeManualDownloadRequired};
use super::models::{
    CURSEFORGE_DATA_PACK_CLASS_ID, CURSEFORGE_MINECRAFT_GAME_ID,
    CURSEFORGE_MOD_CLASS_ID, CURSEFORGE_MODPACK_CLASS_ID,
    CURSEFORGE_RESOURCE_PACK_CLASS_ID, CURSEFORGE_SHADER_PACK_CLASS_ID,
    CurseForgeCategory, CurseForgeContentType, CurseForgeFile,
    CurseForgeFilesQuery, CurseForgeFilesResponse, CurseForgeMod,
    CurseForgeSearchQuery, CurseForgeSearchResponse,
};
use crate::State;

const BASE_URL: &str = "https://api.curseforge.com/v1";
const MAX_PAGE_SIZE: u32 = 50;

#[derive(Deserialize)]
struct DataResponse<T> {
    data: T,
}

pub struct CurseForgeClient {
    http: reqwest::Client,
    api_key: String,
}

impl CurseForgeClient {
    pub async fn from_settings() -> crate::Result<Self> {
        let state = State::get().await?;
        Self::from_state(&state).await
    }

    pub(crate) async fn from_state(state: &State) -> crate::Result<Self> {
        let mut conn = state.pool.acquire().await?;
        let api_key =
            crate::state::Settings::get_curseforge_api_key(&mut conn).await?;
        drop(conn);

        let api_key = api_key.ok_or(CurseForgeError::MissingApiKey)?;
        Self::with_api_key(api_key)
    }

    pub fn with_api_key(api_key: String) -> crate::Result<Self> {
        let api_key = api_key.trim().to_string();
        if api_key.is_empty() {
            return Err(CurseForgeError::MissingApiKey.into());
        }

        let http = reqwest::Client::builder()
            .user_agent(crate::launcher_user_agent())
            .https_only(true)
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().first().and_then(|url| url.host_str())
                    == Some("api.curseforge.com")
                {
                    attempt.stop()
                } else {
                    reqwest::redirect::Policy::limited(10).redirect(attempt)
                }
            }))
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(60))
            .build()?;

        Ok(Self { http, api_key })
    }

    async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> crate::Result<T> {
        let response = self
            .http
            .get(format!("{BASE_URL}{path}"))
            .header("x-api-key", &self.api_key)
            .query(query)
            .send()
            .await?;

        let status = response.status();
        let body = response.bytes().await?;

        if !status.is_success() {
            return Err(CurseForgeError::Api {
                status: status.as_u16(),
                message: api_error_message(&body),
            }
            .into());
        }

        serde_json::from_slice(&body).map_err(|error| {
            CurseForgeError::InvalidResponse(format!("{path}: {error}")).into()
        })
    }

    pub async fn search_mods(
        &self,
        query: &CurseForgeSearchQuery,
    ) -> crate::Result<CurseForgeSearchResponse> {
        let mut params = vec![
            ("gameId", CURSEFORGE_MINECRAFT_GAME_ID.to_string()),
            ("classId", query.project_type.class_id().to_string()),
            ("index", query.index.to_string()),
            ("pageSize", normalize_page_size(query.page_size).to_string()),
        ];

        if let Some(search_filter) = query
            .search_filter
            .as_deref()
            .map(str::trim)
            .filter(|search_filter| !search_filter.is_empty())
        {
            params.push(("searchFilter", search_filter.to_string()));
        }
        if let Some(game_version) = query
            .game_version
            .as_deref()
            .map(str::trim)
            .filter(|game_version| !game_version.is_empty())
        {
            params.push(("gameVersion", game_version.to_string()));
        }
        if let Some(loader) = query.mod_loader_type {
            params.push(("modLoaderType", u32::from(loader).to_string()));
        }
        // CurseForge expects an exploded query array; joining IDs with commas
        // causes the API to ignore the category filter.
        for category_id in &query.category_ids {
            params.push(("categoryIds", category_id.to_string()));
        }
        if let Some(sort_field) = query.sort_field {
            params.push(("sortField", u32::from(sort_field).to_string()));
        }
        if let Some(sort_order) = query.sort_order {
            params.push(("sortOrder", sort_order.as_str().to_string()));
        }

        self.get_json("/mods/search", &params).await
    }

    pub async fn get_categories(
        &self,
        project_type: CurseForgeContentType,
    ) -> crate::Result<Vec<CurseForgeCategory>> {
        let params = [
            ("gameId", CURSEFORGE_MINECRAFT_GAME_ID.to_string()),
            ("classId", project_type.class_id().to_string()),
        ];
        let response: DataResponse<Vec<CurseForgeCategory>> =
            self.get_json("/categories", &params).await?;
        Ok(response.data)
    }

    pub async fn get_mod(&self, mod_id: u64) -> crate::Result<CurseForgeMod> {
        let response: DataResponse<CurseForgeMod> =
            self.get_json(&format!("/mods/{mod_id}"), &[]).await?;
        Ok(response.data)
    }

    pub async fn get_mod_files(
        &self,
        mod_id: u64,
        query: &CurseForgeFilesQuery,
    ) -> crate::Result<CurseForgeFilesResponse> {
        let mut params = vec![
            ("index", query.index.to_string()),
            ("pageSize", normalize_page_size(query.page_size).to_string()),
        ];

        if let Some(game_version) = query
            .game_version
            .as_deref()
            .map(str::trim)
            .filter(|game_version| !game_version.is_empty())
        {
            params.push(("gameVersion", game_version.to_string()));
        }
        if let Some(loader) = query.mod_loader_type {
            params.push(("modLoaderType", u32::from(loader).to_string()));
        }

        self.get_json(&format!("/mods/{mod_id}/files"), &params)
            .await
    }

    pub async fn get_mod_file(
        &self,
        mod_id: u64,
        file_id: u64,
    ) -> crate::Result<CurseForgeFile> {
        let response: DataResponse<CurseForgeFile> = self
            .get_json(&format!("/mods/{mod_id}/files/{file_id}"), &[])
            .await?;
        Ok(response.data)
    }

    pub(super) async fn fingerprint_matches(
        &self,
        fingerprints: &[u32],
    ) -> crate::Result<Vec<CurseForgeFile>> {
        #[derive(Deserialize)]
        struct Match {
            file: CurseForgeFile,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Matches {
            exact_matches: Vec<Match>,
        }
        let response = self
            .http
            .post(format!(
                "{BASE_URL}/fingerprints/{CURSEFORGE_MINECRAFT_GAME_ID}"
            ))
            .header("x-api-key", &self.api_key)
            .json(&serde_json::json!({"fingerprints": fingerprints}))
            .send()
            .await?
            .error_for_status()?
            .json::<DataResponse<Matches>>()
            .await?;
        Ok(response
            .data
            .exact_matches
            .into_iter()
            .map(|entry| entry.file)
            .collect())
    }

    pub(super) async fn download_response(
        &self,
        file: &CurseForgeFile,
        mod_info: &CurseForgeMod,
    ) -> crate::Result<reqwest::Response> {
        let Some(download_url) = file
            .download_url
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty())
        else {
            return Err(manual_download_required(
                mod_info,
                file.id,
                Some(&file.file_name),
            )
            .into());
        };

        let url = url::Url::parse(download_url).map_err(|error| {
            CurseForgeError::InvalidDownloadUrl {
                file_id: file.id,
                reason: error.to_string(),
            }
        })?;
        if url.scheme() != "https" || url.host_str().is_none() {
            return Err(CurseForgeError::InvalidDownloadUrl {
                file_id: file.id,
                reason: "only absolute HTTPS URLs are allowed".into(),
            }
            .into());
        }

        // This request intentionally uses the plain HTTP client: the API key
        // must only ever be sent to the CurseForge API host.
        let response = self.http.get(url).send().await?;
        let status = response.status();
        if !status.is_success() {
            return Err(CurseForgeError::DownloadFailed {
                file_id: file.id,
                status: status.as_u16(),
            }
            .into());
        }
        Ok(response)
    }
}

fn normalize_page_size(page_size: u32) -> u32 {
    if page_size == 0 {
        20
    } else {
        page_size.min(MAX_PAGE_SIZE)
    }
}

fn api_error_message(body: &[u8]) -> String {
    let parsed = serde_json::from_slice::<serde_json::Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .or_else(|| value.get("message"))
                .or_else(|| value.get("errorMessage"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        });
    let message = parsed
        .unwrap_or_else(|| String::from_utf8_lossy(body).trim().to_string());
    message.chars().take(512).collect()
}

fn mod_page_url(mod_info: &CurseForgeMod) -> String {
    if let Some(url) = mod_info
        .links
        .website_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        && url::Url::parse(url).ok().is_some_and(|url| {
            url.scheme() == "https"
                && url.host_str().is_some_and(|host| {
                    host == "curseforge.com"
                        || host.ends_with(".curseforge.com")
                })
        })
    {
        return url.to_string();
    }

    let section = match mod_info.class_id {
        CURSEFORGE_MOD_CLASS_ID => "mc-mods",
        CURSEFORGE_MODPACK_CLASS_ID => "modpacks",
        CURSEFORGE_RESOURCE_PACK_CLASS_ID => "texture-packs",
        CURSEFORGE_DATA_PACK_CLASS_ID => "data-packs",
        CURSEFORGE_SHADER_PACK_CLASS_ID => "shaders",
        _ => "projects",
    };
    format!(
        "https://www.curseforge.com/minecraft/{section}/{}",
        urlencoding::encode(&mod_info.slug)
    )
}

pub(super) fn manual_download_required(
    mod_info: &CurseForgeMod,
    file_id: u64,
    file_name: Option<&str>,
) -> CurseForgeManualDownloadRequired {
    let mod_url = mod_page_url(mod_info);
    let file_url = format!("{}/files/{file_id}", mod_url.trim_end_matches('/'));
    CurseForgeManualDownloadRequired {
        mod_id: mod_info.id,
        file_id,
        mod_url,
        file_url,
        mod_name: Some(mod_info.name.clone()),
        file_name: file_name.map(str::to_string),
    }
}
