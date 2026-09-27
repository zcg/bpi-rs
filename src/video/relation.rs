//! 稿件互动状态查询接口
//!
//! 参考 PiliPlus `Api.videoRelation` 与 `Api.pgcLikeCoinFav`：
//! 一次请求返回点赞、投币、收藏与关注状态。

use serde::{Deserialize, Serialize};

use crate::ids::EpisodeId;
use crate::video::VideoClient;
use crate::video::params::{VideoId, video_id_query_pairs};
use crate::{BilibiliRequest, BpiResult};

const ARCHIVE_RELATION_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/archive/relation";
const PGC_EPISODE_COMMUNITY_ENDPOINT: &str =
    "https://api.bilibili.com/pgc/season/episode/community";

/// `/x/web-interface/archive/relation` 返回的载荷。
///
/// ⚠️ 五个标记字段用 `utils::flexible::bool_field` 宽容反序列化：该接口文档与实测都用
/// **整数** `1`/`0` 表示"是/否"，而部分同类接口用原生 `true`/`false`。若按
/// `#[serde(default)] bool` 建模，`serde_json` 不会把 `1` 解成 `true`，登录态下整个
/// 响应会直接解码失败——而游客请求只返回 `-101`，没有 fixture 能提前发现。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoRelationStatus {
    /// 是否已点赞。
    #[serde(default, deserialize_with = "crate::utils::flexible::bool_field")]
    pub like: bool,
    /// 是否已点踩。
    #[serde(default, deserialize_with = "crate::utils::flexible::bool_field")]
    pub dislike: bool,
    /// 已投硬币数量。
    #[serde(default)]
    pub coin: u8,
    /// 是否已收藏。
    #[serde(default, deserialize_with = "crate::utils::flexible::bool_field")]
    pub favorite: bool,
    /// 是否已收藏至合集。
    #[serde(default, deserialize_with = "crate::utils::flexible::bool_field")]
    pub season_fav: bool,
    /// 是否已关注 UP 主。
    #[serde(default, deserialize_with = "crate::utils::flexible::bool_field")]
    pub attention: bool,
}

/// `/pgc/season/episode/community` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PgcEpisodeCommunity {
    /// 是否已点赞。
    #[serde(default)]
    pub user_community: Option<serde_json::Value>,
    /// 点赞数。
    #[serde(default)]
    pub likes: i64,
    /// 投币数。
    #[serde(default)]
    pub coin_number: i64,
    /// 收藏数。
    #[serde(default)]
    pub favorite: i64,
    /// 弹幕数。
    #[serde(default)]
    pub dm: i64,
    /// 评论数。
    #[serde(default)]
    pub reply: i64,
}

/// `/x/web-interface/archive/relation` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoRelationParams {
    id: VideoId,
}

impl VideoRelationParams {
    /// 使用已验证的视频 ID 创建参数。
    pub fn new(id: VideoId) -> Self {
        Self { id }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        video_id_query_pairs(&self.id)
    }
}

/// `/pgc/season/episode/community` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PgcEpisodeCommunityParams {
    ep_id: EpisodeId,
}

impl PgcEpisodeCommunityParams {
    /// 使用已验证的剧集 ep_id 创建参数。
    pub fn new(ep_id: EpisodeId) -> Self {
        Self { ep_id }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("ep_id", self.ep_id.to_string())]
    }
}

impl<'a> VideoClient<'a> {
    /// 一次查询当前账号对稿件的点赞、投币、收藏与关注状态。
    pub async fn relation(&self, params: VideoRelationParams) -> BpiResult<VideoRelationStatus> {
        self.client
            .get(ARCHIVE_RELATION_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.relation")
            .await
    }

    /// 查询当前账号对 PGC 单集的互动状态与计数。
    pub async fn pgc_episode_community(
        &self,
        params: PgcEpisodeCommunityParams,
    ) -> BpiResult<PgcEpisodeCommunity> {
        self.client
            .get(PGC_EPISODE_COMMUNITY_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.pgc_episode_community")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;
    use crate::ids::Bvid;

    /// 真实响应里标记是**整数**（`1`/`0`）。游客请求只会拿到 `-101`，所以这条路径
    /// 没有契约 fixture 保护——解码失败只会在登录后暴露，回归测试必须钉住。
    #[test]
    fn relation_status_decodes_integer_markers() -> BpiResult<()> {
        let body = r#"{"code":0,"message":"0","data":{"attention":1,"favorite":0,"like":1,"season_fav":0,"dislike":0,"coin":2}}"#;
        let status =
            ApiEnvelope::<VideoRelationStatus>::from_slice(body.as_bytes())?.into_payload()?;

        assert!(status.attention);
        assert!(status.like);
        assert!(!status.favorite);
        assert!(!status.season_fav);
        assert_eq!(status.coin, 2);
        Ok(())
    }

    /// 原生布尔形态同样要能解（不同接口表示不一致）。
    #[test]
    fn relation_status_decodes_bool_markers() -> BpiResult<()> {
        let body = r#"{"code":0,"message":"0","data":{"attention":true,"favorite":false,"like":true,"season_fav":false,"dislike":false,"coin":0}}"#;
        let status =
            ApiEnvelope::<VideoRelationStatus>::from_slice(body.as_bytes())?.into_payload()?;

        assert!(status.like);
        assert!(!status.favorite);
        Ok(())
    }

    #[test]
    fn relation_params_serialize_bvid() -> BpiResult<()> {
        let params = VideoRelationParams::new(VideoId::Bvid("BV1xx411c7mD".parse::<Bvid>()?));

        assert_eq!(
            params.query_pairs(),
            vec![("bvid", "BV1xx411c7mD".to_string())]
        );
        Ok(())
    }

    #[test]
    fn relation_envelope_decodes_all_flags() -> BpiResult<()> {
        let payload = ApiEnvelope::<VideoRelationStatus>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"attention":true,"favorite":false,"season_fav":false,"like":true,"dislike":false,"coin":2}}"#,
        )?
        .into_payload()?;

        assert!(payload.like && payload.attention);
        assert_eq!(payload.coin, 2);
        Ok(())
    }

    #[test]
    fn episode_community_params_serialize_ep_id() -> BpiResult<()> {
        let params = PgcEpisodeCommunityParams::new(EpisodeId::new(1234)?);

        assert_eq!(params.query_pairs(), vec![("ep_id", "1234".to_string())]);
        Ok(())
    }

    #[test]
    fn relation_endpoints_match_documented_urls() {
        assert_eq!(
            ARCHIVE_RELATION_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/archive/relation"
        );
        assert_eq!(
            PGC_EPISODE_COMMUNITY_ENDPOINT,
            "https://api.bilibili.com/pgc/season/episode/community"
        );
    }
}
