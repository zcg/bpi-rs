//! `api.bilibili.com` 口径的搜索建议（与 `s.search` 口径并存）。
//!
//! 两者返回结构**不同**，不能互相替代：
//! - `s.search.bilibili.com/main/suggest`（`SearchSuggest`）：`data` 直接是
//!   `{ tag: [...] }`。
//! - `api.bilibili.com/x/web-interface/suggest`（本文件）：`data` 里还带
//!   `code`/`exp_str`/`stoken`/`total_count`，且 `result` 是**对象**（内含
//!   `tag`），条目字段也多出 `ref`/`spid`/`term`。
//!
//! 字段取自 2026-09-27 匿名实测响应。

use serde::{Deserialize, Serialize};

use crate::search::SearchClient;
use crate::search::suggest::SearchSuggestParams;
use crate::{BilibiliRequest, BpiResult};

const SUGGEST_API_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/suggest";

/// 建议条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchSuggestApiItem {
    /// 建议值（用于回填搜索框）。
    #[serde(default)]
    pub value: String,
    /// 展示名。
    #[serde(default)]
    pub name: String,
    /// 条目类型（实测为字符串）。
    #[serde(default, rename = "type")]
    pub item_type: String,
    /// 原始关键词。
    #[serde(default)]
    pub term: String,
    /// 引用计数。
    #[serde(default)]
    pub reference: i64,
    /// 搜索参数 id（用于跳转到分类搜索结果）。
    #[serde(default)]
    pub spid: i64,
}

/// 建议列表容器。实测 `result` 是对象，不是数组。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchSuggestApiResult {
    /// 建议条目。
    #[serde(default)]
    pub tag: Vec<SearchSuggestApiItem>,
}

/// `x/web-interface/suggest` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchSuggestApiData {
    /// 容器内的业务 code（与 envelope 的 `code` 不是同一个字段）。
    #[serde(default)]
    pub code: i64,
    /// 实验/权重串。
    #[serde(default)]
    pub exp_str: String,
    /// 建议结果。
    #[serde(default)]
    pub result: SearchSuggestApiResult,
    /// 分页游标。
    #[serde(default)]
    pub stoken: String,
    /// 候选总数。
    #[serde(default)]
    pub total_count: i64,
}

impl SearchSuggestApiData {
    /// 建议条目列表。
    pub fn items(&self) -> &[SearchSuggestApiItem] {
        &self.result.tag
    }
}

impl SearchClient<'_> {
    /// 搜索建议（`api.bilibili.com` 口径，带总数与游标）。
    ///
    /// 想要"轻量补全"用 [`crate::search::SearchClient::suggest`]（`s.search` 口径）；
    /// 想要总数 / spid / term 用本方法。
    pub async fn suggest_api(
        &self,
        params: SearchSuggestParams,
    ) -> BpiResult<SearchSuggestApiData> {
        self.client
            .get(SUGGEST_API_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("search.suggest_api")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const SUGGEST_BODY: &str = r#"{"code":0,"message":"0","data":{"code":0,"exp_str":"64778101_72412103","result":{"tag":[{"name":"rust语言","ref":1,"spid":1,"term":"rust","type":"web","value":"rust语言"}]},"stoken":"","total_count":10}}"#;

    /// 实测 `result` 是对象；按数组建模会得到 "invalid type: map, expected a sequence"。
    #[test]
    fn suggest_api_decodes_object_shaped_result() -> BpiResult<()> {
        let payload = ApiEnvelope::<SearchSuggestApiData>::from_slice(SUGGEST_BODY.as_bytes())?
            .into_payload()?;

        assert_eq!(payload.total_count, 10);
        assert_eq!(payload.items().len(), 1);
        assert_eq!(payload.items()[0].value, "rust语言");
        assert_eq!(payload.items()[0].spid, 1);
        assert_eq!(payload.items()[0].item_type, "web");
        Ok(())
    }

    /// 空结果（`tag` 缺失）应降级为空列表，而不是解码失败。
    #[test]
    fn suggest_api_tolerates_missing_tag() -> BpiResult<()> {
        let body =
            r#"{"code":0,"message":"0","data":{"code":0,"result":{},"stoken":"","total_count":0}}"#;
        let payload =
            ApiEnvelope::<SearchSuggestApiData>::from_slice(body.as_bytes())?.into_payload()?;

        assert!(payload.items().is_empty());
        Ok(())
    }
}
