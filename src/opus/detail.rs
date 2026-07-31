//! 图文（Opus）详情、话题与图片上传接口
//!
//! 参考 PiliPlus `Api.opusDetail` / `Api.topicFeed` / `Api.uploadImage` 等实际调用参数。

use serde::{Deserialize, Serialize};

use crate::opus::client::OpusClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const OPUS_DETAIL_ENDPOINT: &str = "https://api.bilibili.com/x/polymer/web-dynamic/v1/opus/detail";
const OPUS_FAV_FEED_ENDPOINT: &str =
    "https://api.bilibili.com/x/polymer/web-dynamic/v1/opus/feed/fav";
const TOPIC_DETAIL_TOP_ENDPOINT: &str = "https://api.bilibili.com/x/topic/web/details/top";
const TOPIC_FEED_ENDPOINT: &str = "https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/topic";
const TOPIC_FAV_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/topic/web/fav/list";
const TOPIC_FAV_ADD_ENDPOINT: &str = "https://api.bilibili.com/x/topic/fav/sub/add";
const TOPIC_FAV_CANCEL_ENDPOINT: &str = "https://api.bilibili.com/x/topic/fav/sub/cancel";
const TOPIC_LIKE_ENDPOINT: &str = "https://api.bilibili.com/x/topic/like";
const UPLOAD_IMAGE_ENDPOINT: &str = "https://api.bilibili.com/x/upload/web/image";

/// `/x/polymer/web-dynamic/v1/opus/detail` 返回的载荷。
///
/// 图文模块结构随排版变化，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpusDetail {
    /// 图文模块列表。
    #[serde(default)]
    pub item: Option<serde_json::Value>,
    /// 阅读与互动统计。
    #[serde(default)]
    pub stat: Option<serde_json::Value>,
}

/// 分页图文或话题动态列表。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpusFeedList {
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: bool,
    /// 条目列表。
    #[serde(default)]
    pub items: Vec<serde_json::Value>,
    /// 下一页偏移量。
    #[serde(default)]
    pub offset: String,
}

/// `/x/topic/web/fav/list` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpusFavTopicList {
    /// 收藏的话题列表。
    #[serde(default)]
    pub topics: Option<Vec<serde_json::Value>>,
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: bool,
}

/// `/x/upload/web/image` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpusUploadedImage {
    /// 图片访问地址。
    #[serde(default)]
    pub image_url: String,
    /// 图片宽度。
    #[serde(default)]
    pub image_width: u32,
    /// 图片高度。
    #[serde(default)]
    pub image_height: u32,
}

/// 图文 ID 参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpusDetailParams {
    opus_id: String,
}

impl OpusDetailParams {
    /// 使用图文 ID 创建参数。
    ///
    /// # Errors
    ///
    /// ID 为空或含非数字字符时返回 [`BpiError::InvalidParameter`]。
    pub fn new(opus_id: impl Into<String>) -> BpiResult<Self> {
        let opus_id = opus_id.into();
        let trimmed = opus_id.trim();
        if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
            return Err(BpiError::invalid_parameter("id", "id must be numeric"));
        }

        Ok(Self {
            opus_id: trimmed.to_string(),
        })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("timezone_offset", "-480".to_string()),
            ("id", self.opus_id.clone()),
        ]
    }
}

/// 分页偏移参数。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpusFeedParams {
    offset: Option<String>,
    page: u32,
}

impl OpusFeedParams {
    /// 创建第一页参数。
    pub fn new() -> Self {
        Self {
            offset: None,
            page: 1,
        }
    }

    /// 设置分页偏移量。
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.offset = Some(offset.into());
        self
    }

    /// 设置页码。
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

    fn fav_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("page", self.page.to_string()),
            ("page_size", "20".to_string()),
        ]
    }

    fn topic_query_pairs(&self, topic_id: u64) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("topic_id", topic_id.to_string()),
            ("sort_by", "2".to_string()),
        ];
        if let Some(offset) = &self.offset {
            pairs.push(("offset", offset.clone()));
        }
        pairs
    }
}

/// 话题操作参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpusTopicParams {
    topic_id: u64,
}

impl OpusTopicParams {
    /// 使用话题 ID 创建参数。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(topic_id: u64) -> BpiResult<Self> {
        if topic_id == 0 {
            return Err(BpiError::invalid_parameter(
                "topic_id",
                "id must be non-zero",
            ));
        }

        Ok(Self { topic_id })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("topic_id", self.topic_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 话题点赞操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpusTopicLikeAction {
    /// 点赞。
    Like,
    /// 取消点赞。
    Cancel,
}

impl OpusTopicLikeAction {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Like => "like",
            Self::Cancel => "cancel_like",
        }
    }
}

impl<'a> OpusClient<'a> {
    /// 获取图文详情。
    pub async fn detail(&self, params: OpusDetailParams) -> BpiResult<OpusDetail> {
        self.client
            .get(OPUS_DETAIL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("opus.detail")
            .await
    }

    /// 获取当前账号收藏的专栏与图文。
    pub async fn fav_feed(&self, params: OpusFeedParams) -> BpiResult<OpusFeedList> {
        self.client
            .get(OPUS_FAV_FEED_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.fav_query_pairs())
            .send_bpi_payload("opus.fav_feed")
            .await
    }

    /// 获取话题顶部详情。
    pub async fn topic_detail(&self, params: OpusTopicParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(TOPIC_DETAIL_TOP_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("topic_id", params.topic_id.to_string())])
            .send_bpi_payload("opus.topic_detail")
            .await
    }

    /// 获取话题动态流。
    pub async fn topic_feed(
        &self,
        topic: OpusTopicParams,
        params: OpusFeedParams,
    ) -> BpiResult<OpusFeedList> {
        self.client
            .get(TOPIC_FEED_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.topic_query_pairs(topic.topic_id))
            .send_bpi_payload("opus.topic_feed")
            .await
    }

    /// 获取收藏的话题列表。
    pub async fn fav_topics(&self, params: OpusFeedParams) -> BpiResult<OpusFavTopicList> {
        self.client
            .get(TOPIC_FAV_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("page_num", params.page.to_string()),
                ("page_size", "24".to_string()),
            ])
            .send_bpi_payload("opus.fav_topics")
            .await
    }

    /// 收藏话题。
    pub async fn add_fav_topic(&self, params: OpusTopicParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOPIC_FAV_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("opus.add_fav_topic")
            .await
            .map(|_| ())
    }

    /// 取消收藏话题。
    pub async fn cancel_fav_topic(&self, params: OpusTopicParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOPIC_FAV_CANCEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("opus.cancel_fav_topic")
            .await
            .map(|_| ())
    }

    /// 点赞或取消点赞话题。
    ///
    /// `up_mid` 是当前登录账号的 mid。
    pub async fn like_topic(
        &self,
        params: OpusTopicParams,
        up_mid: u64,
        action: OpusTopicLikeAction,
    ) -> BpiResult<()> {
        if up_mid == 0 {
            return Err(BpiError::invalid_parameter("up_mid", "id must be non-zero"));
        }
        let csrf = self.client.csrf()?;

        self.client
            .post(TOPIC_LIKE_ENDPOINT)
            .with_bilibili_headers()
            .form(&[
                ("action", action.as_form_value().to_string()),
                ("up_mid", up_mid.to_string()),
                ("topic_id", params.topic_id.to_string()),
                ("business", "topic".to_string()),
                ("csrf", csrf),
            ])
            .send_bpi_optional_payload::<serde_json::Value>("opus.like_topic")
            .await
            .map(|_| ())
    }

    /// 上传图片，返回可用于动态或图文的图片地址。
    pub async fn upload_image(
        &self,
        file_name: impl Into<String>,
        bytes: Vec<u8>,
    ) -> BpiResult<OpusUploadedImage> {
        let csrf = self.client.csrf()?;
        let part = reqwest::multipart::Part::bytes(bytes).file_name(file_name.into());
        let form = reqwest::multipart::Form::new()
            .part("file_up", part)
            .text("biz", "new_dyn")
            .text("category", "daily")
            .text("csrf", csrf);

        self.client
            .post(UPLOAD_IMAGE_ENDPOINT)
            .with_bilibili_headers()
            .multipart(form)
            .send_bpi_payload("opus.upload_image")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_params_reject_non_numeric_id() {
        assert!(OpusDetailParams::new("abc").is_err());
    }

    #[test]
    fn detail_params_include_timezone_offset() -> BpiResult<()> {
        let params = OpusDetailParams::new("999")?;

        assert!(
            params
                .query_pairs()
                .contains(&("timezone_offset", "-480".to_string()))
        );
        Ok(())
    }

    #[test]
    fn feed_params_reject_zero_page() {
        assert!(OpusFeedParams::new().page(0).is_err());
    }

    #[test]
    fn topic_params_reject_zero_id() {
        assert!(OpusTopicParams::new(0).is_err());
    }

    #[test]
    fn like_action_maps_to_documented_values() {
        assert_eq!(OpusTopicLikeAction::Like.as_form_value(), "like");
        assert_eq!(OpusTopicLikeAction::Cancel.as_form_value(), "cancel_like");
    }

    #[test]
    fn opus_endpoints_match_documented_urls() {
        assert_eq!(
            OPUS_DETAIL_ENDPOINT,
            "https://api.bilibili.com/x/polymer/web-dynamic/v1/opus/detail"
        );
        assert_eq!(
            TOPIC_FEED_ENDPOINT,
            "https://api.bilibili.com/x/polymer/web-dynamic/v1/feed/topic"
        );
        assert_eq!(TOPIC_LIKE_ENDPOINT, "https://api.bilibili.com/x/topic/like");
        assert_eq!(
            UPLOAD_IMAGE_ENDPOINT,
            "https://api.bilibili.com/x/upload/web/image"
        );
    }
}
