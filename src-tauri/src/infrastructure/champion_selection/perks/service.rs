//! LCU rune-page API.

use crate::shared::request::lcu_request_response;
use crate::shared::types::RunePage;
use reqwest::{Client, Method, Response, StatusCode};
use tokio::sync::Mutex;

static APPLY_LOCK: Mutex<()> = Mutex::const_new(());
const CURRENT_PAGE_PATH: &str = "/lol-perks/v1/currentpage";

pub async fn get_current_rune_page(client: &Client) -> Result<Option<RunePage>, String> {
    let response = lcu_request_response(client, Method::GET, CURRENT_PAGE_PATH, None).await?;
    if matches!(response.status(), StatusCode::NO_CONTENT | StatusCode::NOT_FOUND) {
        return Ok(None);
    }
    check_response(response, "读取当前符文页")
        .await?
        .json()
        .await
        .map_err(|error| format!("解析当前符文页失败: {error}"))
}

pub async fn apply_rune_build(
    client: &Client,
    page_label: Option<&str>,
    primary_style_id: i32,
    sub_style_id: i32,
    selected_perk_ids: Vec<i32>,
) -> Result<String, String> {
    let _guard = APPLY_LOCK.lock().await;
    let current = get_current_rune_page(client)
        .await?
        .ok_or("LoL 客户端没有当前符文页，请先在游戏客户端选中一页")?;
    let page = update_rune_page(current, page_label, primary_style_id, sub_style_id, selected_perk_ids);
    let path = format!("/lol-perks/v1/pages/{}", page.id);
    let body = serde_json::to_value(&page).map_err(|error| format!("序列化符文页失败: {error}"))?;
    let response = lcu_request_response(client, Method::PUT, &path, Some(body)).await?;
    check_response(response, "更新当前符文页").await?;
    log::info!("已更新当前符文页: {}", page.id);
    Ok(format!("符文页已应用: {}", page.name))
}

fn update_rune_page(
    mut page: RunePage,
    page_label: Option<&str>,
    primary_style_id: i32,
    sub_style_id: i32,
    selected_perk_ids: Vec<i32>,
) -> RunePage {
    if let Some(label) = page_label.map(str::trim).filter(|label| !label.is_empty()) {
        page.name = format!("Nidalee : {label}");
    }
    page.primary_style_id = primary_style_id;
    page.sub_style_id = sub_style_id;
    page.selected_perk_ids = selected_perk_ids;
    page
}

async fn check_response(response: Response, action: &str) -> Result<Response, String> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let body = response.json::<serde_json::Value>().await.unwrap_or_default();
    let mut error = format!("{action}失败: {status}");
    if let Some(message) = body.get("message").and_then(serde_json::Value::as_str) {
        let message: String = message.trim().chars().filter(|ch| !ch.is_control()).take(250).collect();
        if !message.is_empty() {
            error.push_str(" - ");
            error.push_str(&message);
        }
    }
    log::warn!("{error}");
    Err(error)
}

#[cfg(test)]
mod tests {
    use super::update_rune_page;
    use crate::shared::types::RunePage;
    use serde_json::json;

    #[test]
    fn updating_runes_and_name_keeps_the_existing_page_id_and_flags() {
        let original = json!({
            "id": 42, "name": "排位中路", "current": true, "isEditable": true,
            "isDeletable": true, "isValid": true, "primaryStyleId": 8000, "subStyleId": 8100,
            "selectedPerkIds": [8005, 9111, 9104, 8014, 8143, 8135, 5005, 5008, 5001]
        });
        let new_runes = vec![8230, 8226, 8210, 8237, 8242, 8444, 5008, 5008, 5011];
        for (label, expected_name) in [
            (Some("  辛德拉上路  "), "Nidalee : 辛德拉上路"),
            (None, "排位中路"),
            (Some("  "), "排位中路"),
        ] {
            let current: RunePage = serde_json::from_value(original.clone()).unwrap();
            let updated = update_rune_page(current, label, 8200, 8400, new_runes.clone());
            let mut expected = original.clone();
            expected["name"] = json!(expected_name);
            expected["primaryStyleId"] = json!(8200);
            expected["subStyleId"] = json!(8400);
            expected["selectedPerkIds"] = json!(new_runes);
            assert_eq!(serde_json::to_value(updated).unwrap(), expected);
        }
    }
}
