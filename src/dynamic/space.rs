//! 用户空间动态与 @ 搜索接口
//!
//! [查看 API 文档](https://github.com/Yuelioi/bilibili-API-collect/tree/cfc5fddcc8a94b74d91970bb5b4eaeb349addc47/docs/dynamic/space.md)

use serde::{Deserialize, Serialize};

use crate::dynamic::DynamicClient;
use crate::dynamic::all::DynamicItem;
use crate::ids::Mid;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SPACE_FEED_ENDPOINT: &str = "https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/space";
const MENTION_SEARCH_ENDPOINT: &str =
    "https://api.bilibili.com/x/polymer/web-dynamic/v1/mention/search";
const UP_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/polymer/web-dynamic/v1/uplist";
const SPACE_SEARCH_ENDPOINT: &str =
    "https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/space/search";
const TOPIC_FOLD_ENDPOINT: &str = "https://api.bilibili.com/x/topic/web/details/fold";
const TRIBE_DYN_ALL_ENDPOINT: &str = "https://api.bilibili.com/x/tribee/v1/dyn/all";

/// `/x/polymer/web-dynamic/v1/feed/space` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicSpaceFeed {
    /// 是否还有更多动态。
    #[serde(default)]
    pub has_more: bool,
    /// 动态条目列表。
    #[serde(default)]
    pub items: Vec<DynamicItem>,
    /// 下一页偏移量。
    #[serde(default)]
    pub offset: String,
}

/// @ 搜索返回的单个用户。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicMentionUser {
    /// 用户 mid。
    pub mid: Mid,
    /// 用户昵称。
    #[serde(default)]
    pub uname: String,
    /// 用户头像。
    #[serde(default)]
    pub face: String,
    /// 粉丝数。
    #[serde(default)]
    pub fans: i64,
    /// 官方认证类型。
    #[serde(default)]
    pub official_verify_type: i32,
}

/// `/x/polymer/web-dynamic/v1/mention/search` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicMentionSearch {
    /// 匹配的用户列表。
    #[serde(default)]
    pub items: Vec<DynamicMentionUser>,
}

/// `/x/polymer/web-dynamic/v1/feed/space` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicSpaceFeedParams {
    host_mid: Mid,
    offset: Option<String>,
}

impl DynamicSpaceFeedParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(host_mid: Mid) -> Self {
        Self {
            host_mid,
            offset: None,
        }
    }

    /// 设置分页偏移量，来自上一页响应的 `offset`。
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.offset = Some(offset.into());
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("host_mid", self.host_mid.to_string()),
            ("timezone_offset", "-480".to_string()),
            ("features", "itemOpusStyle".to_string()),
        ];
        if let Some(offset) = &self.offset {
            pairs.push(("offset", offset.clone()));
        }
        pairs
    }
}

/// `/x/polymer/web-dynamic/v1/mention/search` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicMentionSearchParams {
    keyword: String,
}

impl DynamicMentionSearchParams {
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

        Ok(Self { keyword })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("keyword", self.keyword.clone())]
    }
}

/// 关注的 UP 面板参数。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DynamicUpListParams {
    offset: Option<String>,
}

impl DynamicUpListParams {
    /// 创建第一页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置分页游标。
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.offset = Some(offset.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("platform", "web".to_string()),
            ("web_location", "333.1365".to_string()),
        ];
        if let Some(offset) = &self.offset {
            pairs.push(("offset", offset.clone()));
        }
        pairs
    }
}

/// 搜索用户动态的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicSpaceSearchParams {
    host_mid: Mid,
    keyword: String,
    page: u32,
    offset: String,
}

impl DynamicSpaceSearchParams {
    /// 使用目标用户与关键词创建参数。
    ///
    /// # Errors
    ///
    /// 关键词为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(host_mid: Mid, keyword: impl Into<String>) -> BpiResult<Self> {
        let keyword = keyword.into();
        if keyword.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "keyword",
                "keyword must not be empty",
            ));
        }

        Ok(Self {
            host_mid,
            keyword,
            page: 1,
            offset: String::new(),
        })
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("page", "page must be positive"));
        }

        self.page = page;
        Ok(self)
    }

    /// 设置翻页偏移。
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.offset = offset.into();
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("host_mid", self.host_mid.to_string()),
            ("keyword", self.keyword.clone()),
            ("page", self.page.to_string()),
            ("offset", self.offset.clone()),
            (
                "features",
                "itemOpusStyle,listOnlyfans,onlyfansQaCard".to_string(),
            ),
            ("web_location", "333.1387".to_string()),
        ]
    }
}

/// 话题折叠动态参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicTopicFoldParams {
    topic_id: u64,
    sort_by: u32,
}

impl DynamicTopicFoldParams {
    /// 使用话题 ID 与排序方式创建参数。
    ///
    /// # Errors
    ///
    /// 话题 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(topic_id: u64, sort_by: u32) -> BpiResult<Self> {
        if topic_id == 0 {
            return Err(BpiError::invalid_parameter(
                "topic_id",
                "id must be non-zero",
            ));
        }

        Ok(Self { topic_id, sort_by })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("topic_id", self.topic_id.to_string()),
            ("sort_by", self.sort_by.to_string()),
        ]
    }
}

/// 圈子（Tribe）动态列表参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicTribeFeedParams {
    tribee_id: u64,
    category_id: Option<u64>,
    sort_type: Option<u32>,
    page: u32,
}

impl DynamicTribeFeedParams {
    /// 使用圈子 ID 创建参数。
    ///
    /// # Errors
    ///
    /// 圈子 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(tribee_id: u64) -> BpiResult<Self> {
        if tribee_id == 0 {
            return Err(BpiError::invalid_parameter(
                "tribee_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            tribee_id,
            category_id: None,
            sort_type: None,
            page: 1,
        })
    }

    /// 指定分类与排序。
    pub fn filters(mut self, category_id: u64, sort_type: u32) -> Self {
        self.category_id = Some(category_id);
        self.sort_type = Some(sort_type);
        self
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter(
                "page_num",
                "page must be positive",
            ));
        }

        self.page = page;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("tribee_id", self.tribee_id.to_string()),
            ("page_size", "20".to_string()),
            ("page_num", self.page.to_string()),
            ("web_location", "333.40165".to_string()),
            (
                "x-bili-device-req-json",
                r#"{"platform":"web","device":"pc","spmid":"333.40165"}"#.to_string(),
            ),
        ];
        if let Some(category_id) = self.category_id {
            pairs.push(("category_id", category_id.to_string()));
        }
        if let Some(sort_type) = self.sort_type {
            pairs.push(("sort_type", sort_type.to_string()));
        }
        pairs
    }
}

impl<'a> DynamicClient<'a> {
    /// 获取指定用户的空间动态流。
    pub async fn space_feed(&self, params: DynamicSpaceFeedParams) -> BpiResult<DynamicSpaceFeed> {
        self.client
            .get(SPACE_FEED_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.space_feed")
            .await
    }

    /// 按关键词搜索可 @ 的用户。
    pub async fn mention_search(
        &self,
        params: DynamicMentionSearchParams,
    ) -> BpiResult<DynamicMentionSearch> {
        self.client
            .get(MENTION_SEARCH_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.mention_search")
            .await
    }

    /// 获取关注的 UP 面板（分页）。
    pub async fn up_list(&self, params: DynamicUpListParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(UP_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.up_list")
            .await
    }

    /// 搜索指定用户的动态。
    pub async fn space_search(
        &self,
        params: DynamicSpaceSearchParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(SPACE_SEARCH_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.space_search")
            .await
    }

    /// 获取话题折叠动态列表。
    pub async fn topic_fold(&self, params: DynamicTopicFoldParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(TOPIC_FOLD_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.topic_fold")
            .await
    }

    /// 获取圈子（Tribe）动态列表。
    pub async fn tribe_feed(&self, params: DynamicTribeFeedParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(TRIBE_DYN_ALL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.tribe_feed")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const TEST_MID: u64 = 1001;

    fn mid() -> BpiResult<Mid> {
        Mid::new(TEST_MID)
    }

    #[test]
    fn space_feed_params_include_web_defaults() -> BpiResult<()> {
        let params = DynamicSpaceFeedParams::new(mid()?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("host_mid", TEST_MID.to_string()),
                ("timezone_offset", "-480".to_string()),
                ("features", "itemOpusStyle".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn space_feed_params_append_offset_when_set() -> BpiResult<()> {
        let params = DynamicSpaceFeedParams::new(mid()?).offset("12345");

        assert!(
            params
                .query_pairs()
                .contains(&("offset", "12345".to_string()))
        );
        Ok(())
    }

    #[test]
    fn mention_search_params_reject_blank_keyword() {
        let err = DynamicMentionSearchParams::new("  ").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "keyword",
                ..
            }
        ));
    }

    #[test]
    fn space_feed_envelope_decodes_items() -> BpiResult<()> {
        let payload = ApiEnvelope::<DynamicSpaceFeed>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"has_more":true,"items":[{"basic":{"comment_id_str":"1","comment_type":1,"like_icon":{},"rid_str":"1"},"id_str":"999","modules":{},"type":"DYNAMIC_TYPE_AV","visible":true}],"offset":"999"}}"#,
        )?
        .into_payload()?;

        assert!(payload.has_more);
        assert_eq!(payload.items.len(), 1);
        assert_eq!(payload.offset, "999");
        Ok(())
    }

    #[test]
    fn mention_search_envelope_decodes_users() -> BpiResult<()> {
        let payload = ApiEnvelope::<DynamicMentionSearch>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"items":[{"mid":1001,"uname":"user","face":"","fans":10,"official_verify_type":-1}]}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.items.len(), 1);
        assert_eq!(payload.items[0].mid.get(), TEST_MID);
        Ok(())
    }

    #[test]
    fn dynamic_space_endpoints_match_documented_urls() {
        assert_eq!(
            SPACE_FEED_ENDPOINT,
            "https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/space"
        );
        assert_eq!(
            MENTION_SEARCH_ENDPOINT,
            "https://api.bilibili.com/x/polymer/web-dynamic/v1/mention/search"
        );
    }
}
