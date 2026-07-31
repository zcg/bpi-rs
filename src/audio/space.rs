//! 用户空间音频投稿列表接口
//!
//! 参考 PiliPlus `Api.spaceAudio` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::audio::AudioClient;
use crate::ids::Mid;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SPACE_AUDIO_ENDPOINT: &str = "https://www.bilibili.com/audio/music-service/web/song/upper";

/// `/audio/music-service/web/song/upper` 返回的载荷。
///
/// 音频条目结构随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AudioSpaceList {
    /// 音频条目。
    #[serde(default)]
    pub data: Option<Vec<serde_json::Value>>,
    /// 音频总数。
    #[serde(default)]
    pub count: u64,
    /// 当前页码。
    #[serde(default)]
    pub pn: u32,
    /// 每页条数。
    #[serde(default)]
    pub ps: u32,
}

/// `/audio/music-service/web/song/upper` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioSpaceListParams {
    uid: Mid,
    page: u32,
}

impl AudioSpaceListParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(uid: Mid) -> Self {
        Self { uid, page: 1 }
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
            ("uid", self.uid.to_string()),
            ("pn", self.page.to_string()),
            ("ps", "20".to_string()),
            ("order", "1".to_string()),
            ("web_location", "333.1387".to_string()),
        ]
    }
}

impl<'a> AudioClient<'a> {
    /// 获取用户空间中的音频投稿列表。
    pub async fn space_audio(&self, params: AudioSpaceListParams) -> BpiResult<AudioSpaceList> {
        self.client
            .get(SPACE_AUDIO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("audio.space_audio")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mid() -> BpiResult<Mid> {
        Mid::new(1001)
    }

    #[test]
    fn space_audio_params_use_fixed_page_size() -> BpiResult<()> {
        let pairs = AudioSpaceListParams::new(mid()?).query_pairs();

        assert!(pairs.contains(&("ps", "20".to_string())));
        assert!(pairs.contains(&("order", "1".to_string())));
        assert!(pairs.contains(&("web_location", "333.1387".to_string())));
        Ok(())
    }

    #[test]
    fn space_audio_params_reject_zero_page() -> BpiResult<()> {
        assert!(AudioSpaceListParams::new(mid()?).page(0).is_err());
        Ok(())
    }

    #[test]
    fn space_audio_endpoint_matches_documented_url() {
        assert_eq!(
            SPACE_AUDIO_ENDPOINT,
            "https://www.bilibili.com/audio/music-service/web/song/upper"
        );
    }
}
