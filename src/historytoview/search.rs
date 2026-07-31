//! 历史记录搜索与稍后再看转存接口
//!
//! 参考 PiliPlus `Api.searchHistory` / `Api.copyToview` / `Api.moveToview`。

use serde::{Deserialize, Serialize};

use crate::historytoview::HistoryToViewClient;
use crate::ids::MediaId;
use crate::{BilibiliRequest, BpiError, BpiResult};

const HISTORY_SEARCH_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/history/search";
const TOVIEW_COPY_ENDPOINT: &str = "https://api.bilibili.com/x/v2/history/toview/copy";
const TOVIEW_MOVE_ENDPOINT: &str = "https://api.bilibili.com/x/v2/history/toview/move";
const TOVIEW_WEB_ENDPOINT: &str = "https://api.bilibili.com/x/v2/history/toview/web";
const TOVIEW_V2_DELS_ENDPOINT: &str = "https://api.bilibili.com/x/v2/history/toview/v2/dels";

/// `/x/web-interface/history/search` 返回的载荷。
///
/// 条目结构与历史记录一致但随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistorySearchData {
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: bool,
    /// 匹配的历史记录条目。
    #[serde(default)]
    pub list: Vec<serde_json::Value>,
    /// 当前页码。
    #[serde(default)]
    pub page: Option<serde_json::Value>,
}

/// `/x/web-interface/history/search` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistorySearchParams {
    keyword: String,
    page: u32,
}

impl HistorySearchParams {
    /// 使用非空关键词创建参数。
    ///
    /// # Errors
    ///
    /// 关键词为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(keyword: impl Into<String>) -> BpiResult<Self> {
        let keyword = keyword.into();
        if keyword.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "keyword",
                "search keyword must not be empty",
            ));
        }

        Ok(Self { keyword, page: 1 })
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }

        self.page = page;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("keyword", self.keyword.clone()),
            ("pn", self.page.to_string()),
            ("business", "archive".to_string()),
        ]
    }
}

/// 稍后再看列表参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ToViewListParams {
    page: u32,
    viewed: u32,
    asc: bool,
}

impl ToViewListParams {
    /// 创建第一页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }

        self.page = page;
        Ok(self)
    }

    /// 设置观看状态筛选：0 全部、2 未看完。
    pub fn viewed(mut self, viewed: u32) -> Self {
        self.viewed = viewed;
        self
    }

    /// 升序排列。
    pub fn asc(mut self, asc: bool) -> Self {
        self.asc = asc;
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("pn", self.page.to_string()),
            ("ps", "20".to_string()),
            ("viewed", self.viewed.to_string()),
            ("key", String::new()),
            ("asc", self.asc.to_string()),
            ("need_split", "true".to_string()),
            ("web_location", "333.881".to_string()),
        ]
    }
}

/// 稍后再看批量删除参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToViewBatchDeleteParams {
    resources: Vec<u64>,
}

impl ToViewBatchDeleteParams {
    /// 使用稿件 avid 列表创建参数。
    ///
    /// # Errors
    ///
    /// 列表为空或包含 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(resources: impl IntoIterator<Item = u64>) -> BpiResult<Self> {
        let resources: Vec<u64> = resources.into_iter().collect();
        if resources.is_empty() || resources.contains(&0) {
            return Err(BpiError::invalid_parameter(
                "resources",
                "at least one non-zero avid is required",
            ));
        }

        Ok(Self { resources })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            (
                "resources",
                self.resources
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 稍后再看内容转存到收藏夹的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToViewTransferParams {
    target_media_id: MediaId,
    resources: Vec<u64>,
}

impl ToViewTransferParams {
    /// 创建转存参数。
    ///
    /// `resources` 是稿件 avid 列表。
    ///
    /// # Errors
    ///
    /// 列表为空或包含 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        target_media_id: MediaId,
        resources: impl IntoIterator<Item = u64>,
    ) -> BpiResult<Self> {
        let resources: Vec<u64> = resources.into_iter().collect();
        if resources.is_empty() || resources.contains(&0) {
            return Err(BpiError::invalid_parameter(
                "resources",
                "at least one non-zero avid is required",
            ));
        }

        Ok(Self {
            target_media_id,
            resources,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("tar_media_id", self.target_media_id.to_string()),
            (
                "resources",
                self.resources
                    .iter()
                    .map(|rid| format!("{rid}:2"))
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("platform", "web".to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> HistoryToViewClient<'a> {
    /// 按关键词搜索历史记录。
    pub async fn search_history(
        &self,
        params: HistorySearchParams,
    ) -> BpiResult<HistorySearchData> {
        self.client
            .get(HISTORY_SEARCH_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("historytoview.search_history")
            .await
    }

    /// 把稍后再看中的视频复制到收藏夹。
    pub async fn copy_toview_to_folder(&self, params: ToViewTransferParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOVIEW_COPY_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("historytoview.copy_toview_to_folder")
            .await
            .map(|_| ())
    }

    /// 把稍后再看中的视频移动到收藏夹。
    pub async fn move_toview_to_folder(&self, params: ToViewTransferParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOVIEW_MOVE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("historytoview.move_toview_to_folder")
            .await
            .map(|_| ())
    }

    /// 获取稍后再看列表（WBI 签名的新版接口）。
    pub async fn toview_web_list(&self, params: ToViewListParams) -> BpiResult<serde_json::Value> {
        let signed_params = self.client.sign_wbi_params(params.query_pairs()).await?;

        self.client
            .get(TOVIEW_WEB_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_params)
            .send_bpi_payload("historytoview.toview_web_list")
            .await
    }

    /// 批量删除稍后再看中的视频。
    pub async fn batch_delete_toview(&self, params: ToViewBatchDeleteParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOVIEW_V2_DELS_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("historytoview.batch_delete_toview")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn search_params_reject_blank_keyword() {
        assert!(HistorySearchParams::new("  ").is_err());
    }

    #[test]
    fn search_params_include_archive_business() -> BpiResult<()> {
        let params = HistorySearchParams::new("rust")?.page(2)?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("keyword", "rust".to_string()),
                ("pn", "2".to_string()),
                ("business", "archive".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn transfer_params_format_resources_with_type() -> BpiResult<()> {
        let params = ToViewTransferParams::new(MediaId::new(1001)?, [111, 222])?;

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("resources", "111:2,222:2".to_string()))
        );
        Ok(())
    }

    #[test]
    fn transfer_params_reject_empty_resources() -> BpiResult<()> {
        assert!(ToViewTransferParams::new(MediaId::new(1001)?, []).is_err());
        Ok(())
    }

    #[test]
    fn search_envelope_keeps_raw_entries() -> BpiResult<()> {
        let payload = ApiEnvelope::<HistorySearchData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"has_more":false,"list":[{"title":"t"}],"page":{"pn":1}}}"#,
        )?
        .into_payload()?;

        assert!(!payload.has_more);
        assert_eq!(payload.list.len(), 1);
        Ok(())
    }

    #[test]
    fn history_search_endpoints_match_documented_urls() {
        assert_eq!(
            HISTORY_SEARCH_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/history/search"
        );
        assert_eq!(
            TOVIEW_COPY_ENDPOINT,
            "https://api.bilibili.com/x/v2/history/toview/copy"
        );
        assert_eq!(
            TOVIEW_MOVE_ENDPOINT,
            "https://api.bilibili.com/x/v2/history/toview/move"
        );
    }
}
