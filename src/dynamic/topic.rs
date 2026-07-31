//! 话题动态、动态详情、草稿与点赞转发列表接口
//!
//! [查看 API 文档](https://github.com/Yuelioi/bilibili-API-collect/tree/cfc5fddcc8a94b74d91970bb5b4eaeb349addc47/docs/dynamic/topic.md)

use serde::{Deserialize, Serialize};

use crate::dynamic::DynamicClient;
use crate::ids::Mid;
use crate::{BilibiliRequest, BpiError, BpiResult};

const TOPIC_DYNAMICS_ENDPOINT: &str =
    "https://api.vc.bilibili.com/topic_svr/v1/topic_svr/fetch_dynamics";
const TOPIC_HISTORY_ENDPOINT: &str =
    "https://api.vc.bilibili.com/topic_svr/v1/topic_svr/topic_history";
const RM_DYNAMIC_ENDPOINT: &str =
    "https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/rm_dynamic";
const GET_DYNAMIC_DETAIL_ENDPOINT: &str =
    "https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/get_dynamic_detail";
const GET_DRAFTS_ENDPOINT: &str =
    "https://api.vc.bilibili.com/dynamic_draft/v1/dynamic_draft/get_drafts";
const PUBLISH_NOW_ENDPOINT: &str =
    "https://api.vc.bilibili.com/dynamic_draft/v1/dynamic_draft/publish_now";
const SPEC_ITEM_LIKES_ENDPOINT: &str =
    "https://api.vc.bilibili.com/dynamic_like/v1/dynamic_like/spec_item_likes";
const REPOST_DETAIL_ENDPOINT: &str =
    "https://api.vc.bilibili.com/dynamic_repost/v1/dynamic_repost/repost_detail";

/// 旧版动态卡片。
///
/// 卡片本体为 JSON 字符串，结构随动态类型变化，保留原始值。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicLegacyCard {
    /// 卡片描述信息。
    #[serde(default)]
    pub desc: Option<serde_json::Value>,
    /// 卡片正文 JSON 字符串。
    #[serde(default)]
    pub card: String,
    /// 扩展信息。
    #[serde(default)]
    pub extend_json: String,
}

/// 话题动态列表载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicTopicFeed {
    /// 动态卡片列表。
    #[serde(default)]
    pub cards: Vec<DynamicLegacyCard>,
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: i32,
    /// 下一页偏移量。
    #[serde(default)]
    pub offset: String,
}

/// `/dynamic_svr/v1/dynamic_svr/get_dynamic_detail` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicLegacyDetail {
    /// 动态卡片。
    #[serde(default)]
    pub card: Option<DynamicLegacyCard>,
    /// 结果状态。
    #[serde(default)]
    pub result: i32,
}

/// 定时动态草稿。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicDraft {
    /// 草稿 ID。
    pub draft_id: u64,
    /// 发布者 mid。
    #[serde(default)]
    pub uid: u64,
    /// 计划发布时间戳。
    #[serde(default)]
    pub publish_time: i64,
    /// 草稿内容 JSON 字符串。
    #[serde(default)]
    pub request: String,
}

/// `/dynamic_draft/v1/dynamic_draft/get_drafts` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicDraftList {
    /// 草稿列表。
    #[serde(default)]
    pub drafts: Option<Vec<DynamicDraft>>,
}

/// 点赞列表中的单个用户。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicLikeUser {
    /// 点赞用户 mid。
    pub uid: Mid,
    /// 点赞时间戳。
    #[serde(default)]
    pub time: i64,
    /// 用户资料。
    #[serde(default)]
    pub user_profile: Option<serde_json::Value>,
}

/// `/dynamic_like/v1/dynamic_like/spec_item_likes` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicLikeList {
    /// 点赞用户列表。
    #[serde(default)]
    pub item_likes: Vec<DynamicLikeUser>,
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: i32,
    /// 点赞总数。
    #[serde(default)]
    pub total_count: i64,
}

/// `/dynamic_repost/v1/dynamic_repost/repost_detail` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicRepostList {
    /// 转发动态卡片列表。
    #[serde(default)]
    pub items: Option<Vec<DynamicLegacyCard>>,
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: i32,
    /// 转发总数。
    #[serde(default)]
    pub total: i64,
    /// 下一页偏移量。
    #[serde(default)]
    pub offset: String,
}

/// 话题标识：名称或数字 ID 二选一。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DynamicTopicId {
    /// 话题名称。
    Name(String),
    /// 话题数字 ID。
    Id(u64),
}

impl DynamicTopicId {
    /// 使用话题名称创建标识。
    ///
    /// # Errors
    ///
    /// 名称为空时返回 [`BpiError::InvalidParameter`]。
    pub fn from_name(name: impl Into<String>) -> BpiResult<Self> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "topic_name",
                "topic name must not be empty",
            ));
        }

        Ok(Self::Name(name))
    }

    /// 使用话题数字 ID 创建标识。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn from_id(id: u64) -> BpiResult<Self> {
        if id == 0 {
            return Err(BpiError::invalid_parameter(
                "topic_id",
                "id must be non-zero",
            ));
        }

        Ok(Self::Id(id))
    }

    fn query_pair(&self) -> (&'static str, String) {
        match self {
            Self::Name(name) => ("topic_name", name.clone()),
            Self::Id(id) => ("topic_id", id.to_string()),
        }
    }
}

/// `/topic_svr/v1/topic_svr/fetch_dynamics` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicTopicFeedParams {
    topic: DynamicTopicId,
    offset: Option<u64>,
}

impl DynamicTopicFeedParams {
    /// 使用话题标识创建参数。
    pub fn new(topic: DynamicTopicId) -> Self {
        Self {
            topic,
            offset: None,
        }
    }

    /// 设置分页偏移量。
    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![self.topic.query_pair(), ("sortby", "2".to_string())];
        if let Some(offset) = self.offset {
            pairs.push(("offset", offset.to_string()));
        }
        pairs
    }
}

/// `/topic_svr/v1/topic_svr/topic_history` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicTopicHistoryParams {
    topic: DynamicTopicId,
    offset_dynamic_id: u64,
}

impl DynamicTopicHistoryParams {
    /// 使用话题标识与偏移动态 ID 创建参数。
    ///
    /// 第一页传 `0`。
    pub fn new(topic: DynamicTopicId, offset_dynamic_id: u64) -> Self {
        Self {
            topic,
            offset_dynamic_id,
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            self.topic.query_pair(),
            ("offset_dynamic_id", self.offset_dynamic_id.to_string()),
        ]
    }
}

/// 以动态 ID 为唯一参数的操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicIdParams {
    dynamic_id: u64,
}

impl DynamicIdParams {
    /// 使用动态 ID 创建参数。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(dynamic_id: u64) -> BpiResult<Self> {
        if dynamic_id == 0 {
            return Err(BpiError::invalid_parameter(
                "dynamic_id",
                "id must be non-zero",
            ));
        }

        Ok(Self { dynamic_id })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("dynamic_id", self.dynamic_id.to_string())]
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("dynamic_id", self.dynamic_id.to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/dynamic_like/v1/dynamic_like/spec_item_likes` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicLikeListParams {
    dynamic_id: u64,
    page: u32,
    page_size: u32,
}

impl DynamicLikeListParams {
    /// 使用动态 ID 创建参数，默认第 1 页、每页 20 条。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(dynamic_id: u64) -> BpiResult<Self> {
        if dynamic_id == 0 {
            return Err(BpiError::invalid_parameter(
                "dynamic_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            dynamic_id,
            page: 1,
            page_size: 20,
        })
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码为 0 或每页条数不在 `1..=20` 范围内时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }
        if !(1..=20).contains(&page_size) {
            return Err(BpiError::invalid_parameter(
                "ps",
                "page size must be between 1 and 20",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("dynamic_id", self.dynamic_id.to_string()),
            ("pn", self.page.to_string()),
            ("ps", self.page_size.to_string()),
        ]
    }
}

/// `/dynamic_repost/v1/dynamic_repost/repost_detail` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicRepostListParams {
    dynamic_id: u64,
    offset: Option<String>,
}

impl DynamicRepostListParams {
    /// 使用动态 ID 创建参数。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(dynamic_id: u64) -> BpiResult<Self> {
        if dynamic_id == 0 {
            return Err(BpiError::invalid_parameter(
                "dynamic_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            dynamic_id,
            offset: None,
        })
    }

    /// 设置分页偏移量，来自上一页响应的 `offset`。
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.offset = Some(offset.into());
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("dynamic_id", self.dynamic_id.to_string())];
        if let Some(offset) = &self.offset {
            pairs.push(("offset", offset.clone()));
        }
        pairs
    }
}

/// `/dynamic_draft/v1/dynamic_draft/publish_now` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicPublishDraftParams {
    draft_id: u64,
}

impl DynamicPublishDraftParams {
    /// 使用草稿 ID 创建参数。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(draft_id: u64) -> BpiResult<Self> {
        if draft_id == 0 {
            return Err(BpiError::invalid_parameter(
                "draft_id",
                "id must be non-zero",
            ));
        }

        Ok(Self { draft_id })
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("draft_id", self.draft_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> DynamicClient<'a> {
    /// 获取话题下包含置顶及热门的动态列表。
    pub async fn topic_dynamics(
        &self,
        params: DynamicTopicFeedParams,
    ) -> BpiResult<DynamicTopicFeed> {
        self.client
            .get(TOPIC_DYNAMICS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.topic_dynamics")
            .await
    }

    /// 获取话题下的历史动态列表。
    pub async fn topic_history(
        &self,
        params: DynamicTopicHistoryParams,
    ) -> BpiResult<DynamicTopicFeed> {
        self.client
            .get(TOPIC_HISTORY_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.topic_history")
            .await
    }

    /// 删除一条动态。
    pub async fn remove_dynamic(&self, params: DynamicIdParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(RM_DYNAMIC_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.remove_dynamic")
            .await
            .map(|_| ())
    }

    /// 获取旧版接口的特定动态卡片信息。
    pub async fn legacy_detail(&self, params: DynamicIdParams) -> BpiResult<DynamicLegacyDetail> {
        self.client
            .get(GET_DYNAMIC_DETAIL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.legacy_detail")
            .await
    }

    /// 获取当前账号的定时动态草稿列表。
    pub async fn drafts(&self) -> BpiResult<DynamicDraftList> {
        self.client
            .get(GET_DRAFTS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("dynamic.drafts")
            .await
    }

    /// 立即发布一条定时动态草稿。
    pub async fn publish_draft_now(
        &self,
        params: DynamicPublishDraftParams,
    ) -> BpiResult<Option<serde_json::Value>> {
        let csrf = self.client.csrf()?;
        let form = reqwest::multipart::Form::new()
            .text("draft_id", params.form_pairs(&csrf)[0].1.clone())
            .text("csrf", csrf);

        self.client
            .post(PUBLISH_NOW_ENDPOINT)
            .with_bilibili_headers()
            .multipart(form)
            .send_bpi_optional_payload("dynamic.publish_draft_now")
            .await
    }

    /// 获取动态的点赞用户列表。
    pub async fn like_list(&self, params: DynamicLikeListParams) -> BpiResult<DynamicLikeList> {
        self.client
            .get(SPEC_ITEM_LIKES_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.like_list")
            .await
    }

    /// 获取动态的转发列表。
    pub async fn repost_list(
        &self,
        params: DynamicRepostListParams,
    ) -> BpiResult<DynamicRepostList> {
        self.client
            .get(REPOST_DETAIL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.repost_list")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn topic_id_rejects_blank_name() {
        assert!(DynamicTopicId::from_name(" ").is_err());
    }

    #[test]
    fn topic_id_rejects_zero_id() {
        assert!(DynamicTopicId::from_id(0).is_err());
    }

    #[test]
    fn topic_feed_params_use_name_pair() -> BpiResult<()> {
        let params = DynamicTopicFeedParams::new(DynamicTopicId::from_name("原神")?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("topic_name", "原神".to_string()),
                ("sortby", "2".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn topic_history_params_include_offset_id() -> BpiResult<()> {
        let params = DynamicTopicHistoryParams::new(DynamicTopicId::from_id(42)?, 0);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("topic_id", "42".to_string()),
                ("offset_dynamic_id", "0".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn dynamic_id_params_duplicate_csrf_for_legacy_form() -> BpiResult<()> {
        let params = DynamicIdParams::new(999)?;

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("dynamic_id", "999".to_string()),
                ("csrf_token", "csrf-token".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn like_list_params_reject_oversized_page_size() -> BpiResult<()> {
        let err = DynamicLikeListParams::new(999)?.page(1, 21).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "ps", .. }
        ));
        Ok(())
    }

    #[test]
    fn repost_list_params_append_offset() -> BpiResult<()> {
        let params = DynamicRepostListParams::new(999)?.offset("abc");

        assert_eq!(
            params.query_pairs(),
            vec![
                ("dynamic_id", "999".to_string()),
                ("offset", "abc".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn topic_feed_envelope_decodes_cards() -> BpiResult<()> {
        let payload = ApiEnvelope::<DynamicTopicFeed>::from_slice(
            br#"{"code":0,"message":"0","data":{"cards":[{"desc":{"dynamic_id":1},"card":"{}","extend_json":"{}"}],"has_more":1,"offset":"123"}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.cards.len(), 1);
        assert_eq!(payload.has_more, 1);
        Ok(())
    }

    #[test]
    fn draft_list_envelope_tolerates_null_drafts() -> BpiResult<()> {
        let payload = ApiEnvelope::<DynamicDraftList>::from_slice(
            br#"{"code":0,"message":"0","data":{"drafts":null}}"#,
        )?
        .into_payload()?;

        assert!(payload.drafts.is_none());
        Ok(())
    }

    #[test]
    fn like_list_envelope_decodes_users() -> BpiResult<()> {
        let payload = ApiEnvelope::<DynamicLikeList>::from_slice(
            br#"{"code":0,"message":"0","data":{"item_likes":[{"uid":1001,"time":1700000000,"user_profile":{}}],"has_more":0,"total_count":1}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.total_count, 1);
        assert_eq!(payload.item_likes[0].uid.get(), 1001);
        Ok(())
    }

    #[test]
    fn dynamic_topic_endpoints_match_documented_urls() {
        assert_eq!(
            TOPIC_DYNAMICS_ENDPOINT,
            "https://api.vc.bilibili.com/topic_svr/v1/topic_svr/fetch_dynamics"
        );
        assert_eq!(
            RM_DYNAMIC_ENDPOINT,
            "https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/rm_dynamic"
        );
        assert_eq!(
            GET_DYNAMIC_DETAIL_ENDPOINT,
            "https://api.vc.bilibili.com/dynamic_svr/v1/dynamic_svr/get_dynamic_detail"
        );
        assert_eq!(
            SPEC_ITEM_LIKES_ENDPOINT,
            "https://api.vc.bilibili.com/dynamic_like/v1/dynamic_like/spec_item_likes"
        );
        assert_eq!(
            REPOST_DETAIL_ENDPOINT,
            "https://api.vc.bilibili.com/dynamic_repost/v1/dynamic_repost/repost_detail"
        );
    }
}
