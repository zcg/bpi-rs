//! 视频 BGM 与电竞赛事接口
//!
//! 参考 PiliPlus `MusicHttp` / `MatchHttp` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::misc::MiscClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const BGM_DETAIL_ENDPOINT: &str = "https://api.bilibili.com/x/copyright-music-publicity/bgm/detail";
const BGM_RECOMMEND_ENDPOINT: &str =
    "https://api.bilibili.com/x/copyright-music-publicity/bgm/recommend_list";
const BGM_WISH_UPDATE_ENDPOINT: &str =
    "https://api.bilibili.com/x/copyright-music-publicity/bgm/wish/update";
const MATCH_INFO_ENDPOINT: &str = "https://api.bilibili.com/x/esports/match/info";

/// `/x/copyright-music-publicity/bgm/detail` 返回的载荷。
///
/// BGM 信息结构随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BgmDetail {
    #[serde(flatten)]
    pub raw: serde_json::Map<String, serde_json::Value>,
}

/// BGM 推荐列表载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BgmRecommendList {
    /// 推荐 BGM 条目。
    #[serde(default)]
    pub list: Vec<serde_json::Value>,
}

/// `/x/esports/match/info` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatchInfo {
    /// 赛事信息。
    #[serde(default)]
    pub contest: Option<serde_json::Value>,
}

/// BGM 收藏状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgmWishState {
    /// 收藏（想听）。
    Wish,
    /// 取消收藏。
    Unwish,
}

impl BgmWishState {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Wish => "1",
            Self::Unwish => "2",
        }
    }
}

/// `/x/copyright-music-publicity/bgm/detail` 与 `recommend_list` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BgmIdParams {
    music_id: String,
}

impl BgmIdParams {
    /// 使用 BGM id 创建参数。
    ///
    /// # Errors
    ///
    /// id 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(music_id: impl Into<String>) -> BpiResult<Self> {
        let music_id = music_id.into();
        if music_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "music_id",
                "id must not be empty",
            ));
        }

        Ok(Self { music_id })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("music_id", self.music_id.clone())]
    }
}

/// `/x/copyright-music-publicity/bgm/wish/update` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BgmWishUpdateParams {
    music_id: String,
    state: BgmWishState,
}

impl BgmWishUpdateParams {
    /// 使用 BGM id 与目标状态创建参数。
    ///
    /// # Errors
    ///
    /// id 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(music_id: impl Into<String>, state: BgmWishState) -> BpiResult<Self> {
        let music_id = music_id.into();
        if music_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "music_id",
                "id must not be empty",
            ));
        }

        Ok(Self { music_id, state })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("music_id", self.music_id.clone()),
            ("state", self.state.as_form_value().to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> MiscClient<'a> {
    /// 获取视频 BGM 详情（WBI 签名）。
    pub async fn bgm_detail(&self, params: BgmIdParams) -> BpiResult<BgmDetail> {
        let mut pairs = params.query_pairs();
        pairs.push(("relation_from", "bgm_page".to_string()));
        let signed_params = self.client.sign_wbi_params(pairs).await?;

        self.client
            .get(BGM_DETAIL_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_params)
            .send_bpi_payload("misc.bgm_detail")
            .await
    }

    /// 获取 BGM 相关推荐。
    pub async fn bgm_recommend(&self, params: BgmIdParams) -> BpiResult<BgmRecommendList> {
        self.client
            .get(BGM_RECOMMEND_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("misc.bgm_recommend")
            .await
    }

    /// 收藏或取消收藏 BGM（想听）。
    pub async fn bgm_wish_update(&self, params: BgmWishUpdateParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(BGM_WISH_UPDATE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("misc.bgm_wish_update")
            .await
            .map(|_| ())
    }

    /// 获取电竞赛事信息。
    pub async fn match_info(&self, cid: u64) -> BpiResult<MatchInfo> {
        if cid == 0 {
            return Err(BpiError::invalid_parameter("cid", "id must be non-zero"));
        }

        self.client
            .get(MATCH_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("cid", cid.to_string())])
            .send_bpi_payload("misc.match_info")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn bgm_id_params_reject_blank_id() {
        assert!(BgmIdParams::new(" ").is_err());
    }

    #[test]
    fn wish_update_params_map_states() -> BpiResult<()> {
        let params = BgmWishUpdateParams::new("1", BgmWishState::Unwish)?;

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("state", "2".to_string()))
        );
        Ok(())
    }

    #[test]
    fn match_info_rejects_zero_cid_internal() {
        // `match_info` 内部对 cid 为 0 直接返回 InvalidParameter。
        let client = crate::BpiClient::new().expect("client builds");
        let misc = MiscClient::new(&client);
        let cid = 0;

        // 通过异步运行时执行一次以验证校验分支；失败分支为 InvalidParameter。
        let result = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime builds")
            .block_on(misc.match_info(cid));

        assert!(matches!(
            result,
            Err(BpiError::InvalidParameter { field: "cid", .. })
        ));
    }

    #[test]
    fn bgm_detail_envelope_keeps_raw_fields() -> BpiResult<()> {
        let payload = ApiEnvelope::<BgmDetail>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"music_id":"1","title":"t"}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.raw["music_id"], "1");
        Ok(())
    }

    #[test]
    fn media_endpoints_match_documented_urls() {
        assert_eq!(
            BGM_DETAIL_ENDPOINT,
            "https://api.bilibili.com/x/copyright-music-publicity/bgm/detail"
        );
        assert_eq!(
            BGM_RECOMMEND_ENDPOINT,
            "https://api.bilibili.com/x/copyright-music-publicity/bgm/recommend_list"
        );
        assert_eq!(
            BGM_WISH_UPDATE_ENDPOINT,
            "https://api.bilibili.com/x/copyright-music-publicity/bgm/wish/update"
        );
        assert_eq!(
            MATCH_INFO_ENDPOINT,
            "https://api.bilibili.com/x/esports/match/info"
        );
    }
}
