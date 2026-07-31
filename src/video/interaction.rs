//! 视频互动状态查询与三连、分享、双端收藏接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/video)

use serde::{Deserialize, Serialize};

use crate::video::VideoClient;
use crate::video::params::{VideoId, video_id_query_pairs};
use crate::{BilibiliRequest, BpiError, BpiResult};

const HAS_LIKE_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/archive/has/like";
const FAVOURED_ENDPOINT: &str = "https://api.bilibili.com/x/v2/fav/video/favoured";
const TRIPLE_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/archive/like/triple";
const SHARE_ADD_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/share/add";
const COLL_RESOURCE_DEAL_ENDPOINT: &str =
    "https://api.bilibili.com/medialist/gateway/coll/resource/deal";
const FEED_DISLIKE_ENDPOINT: &str = "https://app.bilibili.com/x/feed/dislike";
const FEED_DISLIKE_CANCEL_ENDPOINT: &str = "https://app.bilibili.com/x/feed/dislike/cancel";
const FEED_INDEX_APP_ENDPOINT: &str = "https://app.bilibili.com/x/v2/feed/index";

/// `/x/v2/fav/video/favoured` 返回的收藏状态。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VideoFavouredStatus {
    /// 收藏该视频的收藏夹数量。
    #[serde(default)]
    pub count: u64,
    /// 当前账号是否已收藏。
    pub favoured: bool,
}

/// `/x/web-interface/archive/like/triple` 返回的一键三连结果。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VideoTripleResult {
    /// 是否点赞成功。
    pub like: bool,
    /// 是否投币成功。
    pub coin: bool,
    /// 是否收藏成功。
    pub fav: bool,
    /// 实际投出的硬币数量。
    #[serde(default)]
    pub multiply: u8,
}

/// `/medialist/gateway/coll/resource/deal` 返回的收藏结果。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VideoCollectionDealResult {
    /// 是否为未关注用户收藏。
    #[serde(default)]
    pub prompt: bool,
}

/// `/x/web-interface/archive/has/like` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoHasLikeParams {
    id: VideoId,
}

impl VideoHasLikeParams {
    /// 使用已验证的视频 ID 创建参数。
    pub fn new(id: VideoId) -> Self {
        Self { id }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        video_id_query_pairs(&self.id)
    }
}

/// `/x/v2/fav/video/favoured` 的参数。
///
/// 该 endpoint 的 `aid` 字段同时接受 AV 号和 BV 号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFavouredParams {
    id: VideoId,
}

impl VideoFavouredParams {
    /// 使用已验证的视频 ID 创建参数。
    pub fn new(id: VideoId) -> Self {
        Self { id }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let value = match &self.id {
            VideoId::Aid(aid) => aid.to_string(),
            VideoId::Bvid(bvid) => bvid.to_string(),
        };

        vec![("aid", value)]
    }
}

/// `/x/web-interface/archive/like/triple` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoTripleParams {
    id: VideoId,
}

impl VideoTripleParams {
    /// 使用已验证的视频 ID 创建参数。
    pub fn new(id: VideoId) -> Self {
        Self { id }
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = video_id_query_pairs(&self.id);
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }
}

/// `/x/web-interface/share/add` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoShareParams {
    id: VideoId,
    source: String,
    eab_x: u8,
    ramval: u8,
    ga: u8,
}

impl VideoShareParams {
    /// 使用已验证的视频 ID 创建分享参数，并套用 Web 端默认上报值。
    pub fn new(id: VideoId) -> Self {
        Self {
            id,
            source: "web_normal".to_string(),
            eab_x: 2,
            ramval: 0,
            ga: 1,
        }
    }

    /// 覆盖分享来源标识。
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = source.into();
        self
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = video_id_query_pairs(&self.id);
        pairs.push(("eab_x", self.eab_x.to_string()));
        pairs.push(("ramval", self.ramval.to_string()));
        pairs.push(("source", self.source.clone()));
        pairs.push(("ga", self.ga.to_string()));
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }
}

/// `/medialist/gateway/coll/resource/deal` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoCollectionDealParams {
    rid: u64,
    add_media_ids: Vec<String>,
    del_media_ids: Vec<String>,
}

impl VideoCollectionDealParams {
    /// 创建双端收藏操作参数。
    ///
    /// `add_media_ids` 与 `del_media_ids` 不能同时为空。
    pub fn new(
        rid: u64,
        add_media_ids: impl IntoIterator<Item = impl Into<String>>,
        del_media_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> BpiResult<Self> {
        if rid == 0 {
            return Err(BpiError::invalid_parameter("rid", "id must be non-zero"));
        }

        let add_media_ids = normalize_media_ids("add_media_ids", add_media_ids)?;
        let del_media_ids = normalize_media_ids("del_media_ids", del_media_ids)?;

        if add_media_ids.is_empty() && del_media_ids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "media_ids",
                "at least one add or delete media id is required",
            ));
        }

        Ok(Self {
            rid,
            add_media_ids,
            del_media_ids,
        })
    }

    pub(crate) fn form_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("rid", self.rid.to_string()), ("type", "2".to_string())];

        if !self.add_media_ids.is_empty() {
            pairs.push(("add_media_ids", self.add_media_ids.join(",")));
        }
        if !self.del_media_ids.is_empty() {
            pairs.push(("del_media_ids", self.del_media_ids.join(",")));
        }

        pairs
    }
}

/// 推荐卡片不感兴趣反馈参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoFeedDislikeParams {
    goto: &'static str,
    id: u64,
    reason_id: Option<u32>,
    feedback_id: Option<u32>,
}

impl VideoFeedDislikeParams {
    /// 创建不感兴趣反馈参数。
    ///
    /// `goto` 是卡片类型（如 `av`），`id` 是目标 ID。
    ///
    /// # Errors
    ///
    /// id 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(goto: &'static str, id: u64) -> BpiResult<Self> {
        if goto.is_empty() {
            return Err(BpiError::invalid_parameter(
                "goto",
                "goto must not be empty",
            ));
        }
        if id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }

        Ok(Self {
            goto,
            id,
            reason_id: None,
            feedback_id: None,
        })
    }

    /// 指定不感兴趣原因（与 `feedback_id` 二选一）。
    ///
    /// # Errors
    ///
    /// 已设置过 feedback_id 时返回 [`BpiError::InvalidParameter`]。
    pub fn reason_id(mut self, reason_id: u32) -> BpiResult<Self> {
        if self.feedback_id.is_some() {
            return Err(BpiError::invalid_parameter(
                "reason_id",
                "reason_id and feedback_id are mutually exclusive",
            ));
        }

        self.reason_id = Some(reason_id);
        Ok(self)
    }

    /// 指定反馈 id（与 `reason_id` 二选一）。
    ///
    /// # Errors
    ///
    /// 已设置过 reason_id 时返回 [`BpiError::InvalidParameter`]。
    pub fn feedback_id(mut self, feedback_id: u32) -> BpiResult<Self> {
        if self.reason_id.is_some() {
            return Err(BpiError::invalid_parameter(
                "feedback_id",
                "reason_id and feedback_id are mutually exclusive",
            ));
        }

        self.feedback_id = Some(feedback_id);
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("goto", self.goto.to_string()),
            ("id", self.id.to_string()),
            ("build", "1".to_string()),
            ("mobi_app", "android".to_string()),
        ];
        if let Some(reason_id) = self.reason_id {
            pairs.push(("reason_id", reason_id.to_string()));
        }
        if let Some(feedback_id) = self.feedback_id {
            pairs.push(("feedback_id", feedback_id.to_string()));
        }
        pairs
    }
}

/// APP 端推荐流参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFeedIndexAppParams {
    idx: u64,
    pull: bool,
}

impl VideoFeedIndexAppParams {
    /// 创建 APP 推荐流参数。
    ///
    /// `idx` 是刷新序号，首页传 0；`pull` 为 `true` 表示下拉刷新。
    pub fn new(idx: u64, pull: bool) -> Self {
        Self { idx, pull }
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("build", "2001100".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("channel", "master".to_string()),
            ("column", "4".to_string()),
            ("device", "pad".to_string()),
            ("device_name", "android".to_string()),
            ("device_type", "0".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("flush", "5".to_string()),
            ("fnval", "976".to_string()),
            ("fnver", "0".to_string()),
            ("force_host", "2".to_string()),
            ("fourk", "1".to_string()),
            ("guidance", "0".to_string()),
            ("https_url_req", "0".to_string()),
            ("idx", self.idx.to_string()),
            ("mobi_app", "android_hd".to_string()),
            ("network", "wifi".to_string()),
            ("platform", "android".to_string()),
            ("player_net", "1".to_string()),
            ("pull", if self.pull { "true" } else { "false" }.to_string()),
            ("qn", "32".to_string()),
            ("recsys_mode", "0".to_string()),
            ("splash_id", String::new()),
            (
                "statistics",
                r#"{"appId":5,"platform":3,"version":"2.0.1","abtest":""}"#.to_string(),
            ),
            ("voice_balance", "0".to_string()),
        ]
    }
}

fn normalize_media_ids(
    field: &'static str,
    values: impl IntoIterator<Item = impl Into<String>>,
) -> BpiResult<Vec<String>> {
    values
        .into_iter()
        .map(|value| {
            let value = value.into();
            let trimmed = value.trim();
            if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
                return Err(BpiError::invalid_parameter(field, "id must be numeric"));
            }

            Ok(trimmed.to_string())
        })
        .collect()
}

impl<'a> VideoClient<'a> {
    /// 查询当前账号近期是否给视频点过赞。
    ///
    /// 返回值为 Bilibili 的原始标志位：`1` 表示已点赞，`0` 表示未点赞，
    /// 负值表示未登录或不可用。
    pub async fn has_like(&self, params: VideoHasLikeParams) -> BpiResult<i32> {
        self.client
            .get(HAS_LIKE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.has_like")
            .await
    }

    /// 查询当前账号是否已收藏该视频。
    pub async fn favoured(&self, params: VideoFavouredParams) -> BpiResult<VideoFavouredStatus> {
        self.client
            .get(FAVOURED_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.favoured")
            .await
    }

    /// 对视频执行一键三连。
    pub async fn triple(&self, params: VideoTripleParams) -> BpiResult<VideoTripleResult> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TRIPLE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("video.triple")
            .await
    }

    /// 上报一次视频分享，返回分享后的分享总数。
    ///
    /// 该 endpoint 需要账号 cookie 中包含 `buvid3`，否则容易触发风控。
    pub async fn share(&self, params: VideoShareParams) -> BpiResult<u64> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SHARE_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("video.share")
            .await
    }

    /// 提交推荐卡片"不感兴趣"反馈（APP 端）。
    pub async fn feed_dislike(&self, params: VideoFeedDislikeParams) -> BpiResult<()> {
        self.client
            .get(FEED_DISLIKE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("video.feed_dislike")
            .await
            .map(|_| ())
    }

    /// 取消推荐卡片"不感兴趣"反馈（APP 端）。
    pub async fn feed_dislike_cancel(&self, params: VideoFeedDislikeParams) -> BpiResult<()> {
        self.client
            .get(FEED_DISLIKE_CANCEL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("video.feed_dislike_cancel")
            .await
            .map(|_| ())
    }

    /// 获取 APP 端首页推荐流。
    pub async fn feed_index_app(
        &self,
        params: VideoFeedIndexAppParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(FEED_INDEX_APP_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.feed_index_app")
            .await
    }

    /// 使用双端收藏 endpoint 添加或移除视频收藏。
    ///
    /// 与 [`Self::favorite`](VideoClient::favorite) 的区别是该 endpoint 把 CSRF 放在查询串里。
    pub async fn collection_deal(
        &self,
        params: VideoCollectionDealParams,
    ) -> BpiResult<VideoCollectionDealResult> {
        let csrf = self.client.csrf()?;

        self.client
            .post(COLL_RESOURCE_DEAL_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .form(&params.form_pairs())
            .send_bpi_payload("video.collection_deal")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;
    use crate::ids::{Aid, Bvid};

    const TEST_AID: u64 = 12_345;
    const TEST_BVID: &str = "BV1xx411c7mD";

    fn aid_id() -> BpiResult<VideoId> {
        Ok(VideoId::Aid(Aid::new(TEST_AID)?))
    }

    fn bvid_id() -> BpiResult<VideoId> {
        Ok(VideoId::Bvid(TEST_BVID.parse::<Bvid>()?))
    }

    #[test]
    fn has_like_params_serialize_aid() -> BpiResult<()> {
        let params = VideoHasLikeParams::new(aid_id()?);

        assert_eq!(params.query_pairs(), vec![("aid", TEST_AID.to_string())]);
        Ok(())
    }

    #[test]
    fn favoured_params_always_use_aid_field() -> BpiResult<()> {
        let params = VideoFavouredParams::new(bvid_id()?);

        assert_eq!(params.query_pairs(), vec![("aid", TEST_BVID.to_string())]);
        Ok(())
    }

    #[test]
    fn triple_params_append_csrf() -> BpiResult<()> {
        let params = VideoTripleParams::new(bvid_id()?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("bvid", TEST_BVID.to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn share_params_apply_web_defaults() -> BpiResult<()> {
        let params = VideoShareParams::new(aid_id()?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("aid", TEST_AID.to_string()),
                ("eab_x", "2".to_string()),
                ("ramval", "0".to_string()),
                ("source", "web_normal".to_string()),
                ("ga", "1".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn share_params_allow_custom_source() -> BpiResult<()> {
        let params = VideoShareParams::new(aid_id()?).source("web_video_detail");

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("source", "web_video_detail".to_string()))
        );
        Ok(())
    }

    #[test]
    fn collection_deal_params_join_media_ids() -> BpiResult<()> {
        let params = VideoCollectionDealParams::new(TEST_AID, ["1001", "1002"], ["2001"])?;

        assert_eq!(
            params.form_pairs(),
            vec![
                ("rid", TEST_AID.to_string()),
                ("type", "2".to_string()),
                ("add_media_ids", "1001,1002".to_string()),
                ("del_media_ids", "2001".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn collection_deal_params_reject_empty_media_ids() {
        let err =
            VideoCollectionDealParams::new(TEST_AID, Vec::<String>::new(), Vec::<String>::new())
                .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "media_ids",
                ..
            }
        ));
    }

    #[test]
    fn collection_deal_params_reject_non_numeric_media_id() {
        let err = VideoCollectionDealParams::new(TEST_AID, ["not-a-number"], Vec::<String>::new())
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "add_media_ids",
                ..
            }
        ));
    }

    #[test]
    fn has_like_envelope_decodes_flag() -> BpiResult<()> {
        let payload =
            ApiEnvelope::<i32>::from_slice(br#"{"code":0,"message":"0","ttl":1,"data":1}"#)?
                .into_payload()?;

        assert_eq!(payload, 1);
        Ok(())
    }

    #[test]
    fn favoured_envelope_decodes_status() -> BpiResult<()> {
        let payload = ApiEnvelope::<VideoFavouredStatus>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"count":3,"favoured":true}}"#,
        )?
        .into_payload()?;

        assert_eq!(
            payload,
            VideoFavouredStatus {
                count: 3,
                favoured: true
            }
        );
        Ok(())
    }

    #[test]
    fn triple_envelope_decodes_result() -> BpiResult<()> {
        let payload = ApiEnvelope::<VideoTripleResult>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"like":true,"coin":true,"fav":true,"multiply":2}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.multiply, 2);
        assert!(payload.like && payload.coin && payload.fav);
        Ok(())
    }

    #[test]
    fn share_envelope_decodes_share_count() -> BpiResult<()> {
        let payload =
            ApiEnvelope::<u64>::from_slice(br#"{"code":0,"message":"0","ttl":1,"data":128}"#)?
                .into_payload()?;

        assert_eq!(payload, 128);
        Ok(())
    }

    #[test]
    fn collection_deal_envelope_decodes_prompt() -> BpiResult<()> {
        let payload = ApiEnvelope::<VideoCollectionDealResult>::from_slice(
            br#"{"code":0,"message":"0","data":{"prompt":false}}"#,
        )?
        .into_payload()?;

        assert!(!payload.prompt);
        Ok(())
    }

    #[test]
    fn interaction_endpoints_match_documented_urls() {
        assert_eq!(
            HAS_LIKE_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/archive/has/like"
        );
        assert_eq!(
            FAVOURED_ENDPOINT,
            "https://api.bilibili.com/x/v2/fav/video/favoured"
        );
        assert_eq!(
            TRIPLE_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/archive/like/triple"
        );
        assert_eq!(
            SHARE_ADD_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/share/add"
        );
        assert_eq!(
            COLL_RESOURCE_DEAL_ENDPOINT,
            "https://api.bilibili.com/medialist/gateway/coll/resource/deal"
        );
    }
}
