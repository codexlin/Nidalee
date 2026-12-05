//! LCU rune-page API.

use crate::shared::request::lcu_request_response;
use crate::shared::types::{CreateRunePageRequest, RunePage};
use crate::shared::utils::lcu_get;
use reqwest::{Client, Method, Response, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use tauri_plugin_store::StoreExt;
use tokio::sync::Mutex;
use ts_rs::TS;

static APPLY_LOCK: Mutex<()> = Mutex::const_new(());
const PAGES_PATH: &str = "/lol-perks/v1/pages";
const INVENTORY_PATH: &str = "/lol-perks/v1/inventory";

#[derive(Deserialize)]
struct RuneAccount {
    puuid: String,
}

#[derive(Serialize, Deserialize)]
struct ManagedPage {
    id: i64,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RuneInventory {
    can_add_custom_page: bool,
    custom_page_count: u32,
    owned_page_count: u32,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/types/generated/RunePageChoice.ts")]
struct RunePageChoice {
    revision: String,
    name: String,
    current: bool,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/types/generated/RunePageLimit.ts")]
pub struct RunePageLimit {
    kind: String,
    message: String,
    pages: Vec<RunePageChoice>,
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum RuneApplyError {
    Message(String),
    PageLimit(RunePageLimit),
}

impl From<String> for RuneApplyError {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

fn page_revision(account: &str, page: &RunePage) -> String {
    let snapshot = json!([
        account,
        page.id,
        page.name,
        page.primary_style_id,
        page.sub_style_id,
        page.selected_perk_ids
    ]);
    format!("{:x}", Sha256::digest(snapshot.to_string()))
}

impl RuneInventory {
    fn page_limit(&self, account: &str, pages: &[RunePage]) -> Option<RunePageLimit> {
        if self.can_add_custom_page || self.custom_page_count < self.owned_page_count {
            return None;
        }
        let pages: Vec<_> = pages
            .iter()
            .filter(|page| page.is_editable)
            .map(|page| RunePageChoice {
                revision: page_revision(account, page),
                name: page.name.clone(),
                current: page.current,
            })
            .collect();
        let guidance = if pages.is_empty() {
            "请在英雄联盟客户端检查符文页位。"
        } else {
            "可在构建中心手动应用，并选择一张要交给 Nidalee 管理的符文页。"
        };
        Some(RunePageLimit {
            kind: "runePageLimit".into(),
            message: format!(
                "符文页位已满（{}/{}）。{guidance}",
                self.custom_page_count, self.owned_page_count
            ),
            pages,
        })
    }
}

pub async fn get_rune_pages(client: &Client) -> Result<Vec<RunePage>, String> {
    log::info!("开始获取符文页面列表");
    let result: Result<Vec<RunePage>, String> = lcu_get(client, PAGES_PATH).await;
    match &result {
        Ok(pages) => log::info!("成功获取到 {} 个符文页面", pages.len()),
        Err(e) => log::error!("获取符文页面失败: {}", e),
    }
    result
}

/// 获取当前活跃的符文页面
pub async fn get_current_rune_page(client: &Client) -> Result<Option<RunePage>, String> {
    let pages: Vec<RunePage> = get_rune_pages(client).await?;
    Ok(pages.into_iter().find(|page| page.current))
}

/// 创建新的符文页面
async fn create_rune_page(
    client: &Client,
    name: &str,
    primary_style_id: i32,
    sub_style_id: i32,
    selected_perk_ids: Vec<i32>,
) -> Result<RunePage, String> {
    log::info!("开始创建符文页面: {}", name);
    log::info!("主系ID: {}, 副系ID: {}", primary_style_id, sub_style_id);
    log::info!("符文IDs: {:?}", selected_perk_ids);

    let request = CreateRunePageRequest {
        name: name.to_string(),
        primary_style_id,
        sub_style_id,
        selected_perk_ids,
    };

    let body = serde_json::to_value(request).map_err(|e| format!("序列化创建符文页面请求失败: {}", e))?;

    let response = lcu_request_response(client, Method::POST, PAGES_PATH, Some(body)).await?;
    let page: RunePage = check_write_response(response, "创建专属符文页")
        .await?
        .json()
        .await
        .map_err(|error| format!("读取新建符文页失败: {error}"))?;
    log::info!("成功创建符文页面: {}", page.name);
    Ok(page)
}

fn managed_page<'a>(pages: &'a [RunePage], saved: Option<&ManagedPage>) -> Option<&'a RunePage> {
    let saved = saved?;
    pages
        .iter()
        .find(|page| page.is_editable && page.id == saved.id && page.name == saved.name)
}

async fn update_rune_page(
    client: &Client,
    mut page: RunePage,
    name: String,
    primary_style_id: i32,
    sub_style_id: i32,
    selected_perk_ids: Vec<i32>,
) -> Result<RunePage, String> {
    page.name = name;
    page.primary_style_id = primary_style_id;
    page.sub_style_id = sub_style_id;
    page.selected_perk_ids = selected_perk_ids;

    let path = format!("{PAGES_PATH}/{}", page.id);
    let body = serde_json::to_value(&page).map_err(|error| format!("序列化符文页失败: {error}"))?;
    let response = lcu_request_response(client, Method::PUT, &path, Some(body)).await?;
    check_write_response(response, "更新专属符文页").await?;
    Ok(page)
}

fn application_result(page: &RunePage, activation: Result<(), String>) -> Result<String, String> {
    activation.map_err(|error| format!("符文已写入「{}」，但未能确认激活: {error}", page.name))?;
    Ok(format!("符文页已应用: {}", page.name))
}

async fn activate_rune_page(client: &Client, page_id: i64) -> Result<(), String> {
    let response = lcu_request_response(client, Method::PUT, "/lol-perks/v1/currentpage", Some(json!(page_id))).await?;
    check_write_response(response, "激活符文页").await?;
    log::info!("已将符文页设为当前页: {page_id}");
    Ok(())
}

async fn check_write_response(response: Response, action: &str) -> Result<Response, String> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let body = response.json::<serde_json::Value>().await.unwrap_or_default();
    let error = write_error(action, status, &body);
    log::warn!("{error}");
    Err(error)
}

fn write_error(action: &str, status: StatusCode, body: &serde_json::Value) -> String {
    let mut error = format!("{action}失败: {status}");
    if let Some(message) = body.get("message").and_then(serde_json::Value::as_str) {
        let message: String = message.trim().chars().filter(|ch| !ch.is_control()).take(250).collect();
        if !message.is_empty() {
            error.push_str(" - ");
            error.push_str(&message);
        }
    }
    error
}

fn replacement_page<'a>(pages: &'a [RunePage], account: &str, revision: &str) -> Result<&'a RunePage, String> {
    pages
        .iter()
        .find(|page| page.is_editable && page_revision(account, page) == revision)
        .ok_or_else(|| "所选符文页已变化，请重新应用并选择符文页".into())
}

/// 应用符文配置到游戏中。
///
/// 自动应用仅复用本账号记录中仍保留原名的页面。
pub async fn apply_rune_build(
    app: &tauri::AppHandle,
    client: &Client,
    page_label: &str,
    primary_style_id: i32,
    sub_style_id: i32,
    selected_perk_ids: Vec<i32>,
    replacement_revision: Option<&str>,
) -> Result<String, RuneApplyError> {
    let _guard = APPLY_LOCK.lock().await;
    let account: RuneAccount = lcu_get(client, "/lol-summoner/v1/current-summoner").await?;
    if account.puuid.trim().is_empty() {
        return Err(RuneApplyError::Message("无法识别当前账号，已停止应用符文".into()));
    }
    let store = app
        .store("managed-rune-pages.json")
        .map_err(|error| error.to_string())?;
    let saved = store
        .get(&account.puuid)
        .map(serde_json::from_value::<ManagedPage>)
        .transpose()
        .map_err(|error| format!("读取专属符文页记录失败: {error}"))?;
    let pages = get_rune_pages(client).await?;
    let confirmed_page = replacement_revision
        .map(|revision| replacement_page(&pages, &account.puuid, revision))
        .transpose()?;
    let page_name = format!("Nidalee : {page_label}");
    let mut target = managed_page(&pages, saved.as_ref());
    if target.is_none() {
        match lcu_get::<RuneInventory>(client, INVENTORY_PATH).await {
            Ok(inventory) => {
                if let Some(limit) = inventory.page_limit(&account.puuid, &pages) {
                    if let Some(page) = confirmed_page {
                        target = Some(page);
                    } else {
                        log::warn!("{}", limit.message);
                        return Err(RuneApplyError::PageLimit(limit));
                    }
                }
            }
            Err(error) => log::warn!("读取符文页位失败，将尝试创建专属页: {error}"),
        }
    }
    let applied_page = if let Some(page) = target {
        update_rune_page(
            client,
            page.clone(),
            page_name,
            primary_style_id,
            sub_style_id,
            selected_perk_ids,
        )
        .await?
    } else {
        create_rune_page(client, &page_name, primary_style_id, sub_style_id, selected_perk_ids).await?
    };

    store.set(
        &account.puuid,
        json!(ManagedPage {
            id: applied_page.id,
            name: applied_page.name.clone()
        }),
    );
    store
        .save()
        .map_err(|error| format!("符文已写入，但保存专属页记录失败: {error}"))?;
    Ok(application_result(
        &applied_page,
        activate_rune_page(client, applied_page.id).await,
    )?)
}

#[cfg(test)]
mod tests {
    use super::{managed_page, page_revision, replacement_page, write_error, ManagedPage, RuneInventory};
    use crate::shared::types::RunePage;
    use reqwest::StatusCode;
    use serde_json::json;

    fn page(id: i64, current: bool, editable: bool, deletable: bool) -> RunePage {
        RunePage {
            id,
            name: format!("page-{id}"),
            current,
            is_editable: editable,
            is_deletable: deletable,
            is_valid: true,
            primary_style_id: 8000,
            sub_style_id: 8100,
            selected_perk_ids: vec![],
        }
    }

    #[test]
    fn leaves_personal_editable_pages_untouched() {
        let pages = vec![page(1, false, true, true), page(2, true, true, true)];
        assert!(managed_page(&pages, None).is_none());
    }

    #[test]
    fn reuses_only_recorded_id_and_unchanged_name() {
        let saved = ManagedPage {
            id: 2,
            name: "page-2".into(),
        };
        let pages = vec![page(1, true, true, true), page(2, false, true, true)];
        assert_eq!(managed_page(&pages, Some(&saved)).map(|p| p.id), Some(2));
        let mut renamed = page(2, true, true, true);
        renamed.name = "个人配置".into();
        assert!(managed_page(&[renamed], Some(&saved)).is_none());
    }

    #[test]
    fn reports_written_page_when_activation_fails() {
        let applied = page(9, false, true, true);
        let result = super::application_result(&applied, Err("503".into()));
        assert_eq!(result.unwrap_err(), "符文已写入「page-9」，但未能确认激活: 503");
    }

    #[test]
    fn never_selects_non_editable_page() {
        let pages = vec![page(1, true, false, true), page(2, false, false, true)];
        let saved = ManagedPage {
            id: 2,
            name: "page-2".into(),
        };
        assert!(managed_page(&pages, Some(&saved)).is_none());
    }

    #[test]
    fn full_inventory_lists_only_editable_pages_and_the_confirmed_page_is_selected() {
        let inventory: RuneInventory = serde_json::from_value(json!({
            "canAddCustomPage": false, "customPageCount": 2, "ownedPageCount": 2
        }))
        .unwrap();
        let pages = [page(1, true, true, true), page(2, false, false, false)];
        let limit = inventory.page_limit("account", &pages).unwrap();
        assert!(limit.message.contains("2/2"));
        assert_eq!(limit.pages.len(), 1);
        assert_eq!(
            replacement_page(&pages, "account", &limit.pages[0].revision)
                .unwrap()
                .id,
            1
        );
    }

    #[test]
    fn available_slots_do_not_offer_to_overwrite_a_personal_page() {
        let inventory = RuneInventory {
            can_add_custom_page: true,
            custom_page_count: 1,
            owned_page_count: 2,
        };
        assert!(inventory.page_limit("account", &[page(1, true, true, true)]).is_none());
    }

    #[test]
    fn changed_contents_or_account_invalidate_the_confirmation() {
        let mut original = page(1, true, true, true);
        let revision = page_revision("account-a", &original);
        assert!(replacement_page(&[original.clone()], "account-b", &revision).is_err());
        original.selected_perk_ids = vec![8005];
        assert!(replacement_page(&[original], "account-a", &revision).is_err());
    }

    #[test]
    fn create_error_preserves_the_client_message() {
        assert_eq!(
            write_error(
                "创建专属符文页",
                StatusCode::BAD_REQUEST,
                &json!({"errorCode": "RPC_ERROR", "message": "Max pages reached"})
            ),
            "创建专属符文页失败: 400 Bad Request - Max pages reached"
        );
    }
}
