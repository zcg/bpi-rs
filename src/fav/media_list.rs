//! 播单（medialist）视频列表与空间收藏夹概览接口
//!
//! 参考 PiliPlus `UserHttp.getMediaList` / `FavHttp.spaceFav` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::fav::FavClient;
use crate::ids::Mid;
use crate::{BilibiliRequest, BpiError, BpiResult};

const MEDIA_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/v2/medialist/resource/list";
const FOLDER_SPACE_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/folder/space";
const MEDIA_LIST_HISTORY_ENDPOINT: &str = "https://api.bilibili.com/x/v1/medialist/history";

/// `/x/v2/medialist/resource/list` 返回的载荷。
///
/// 播单条目结构随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaListData {
    /// 播单条目。
    #[serde(default)]
    pub medias: Option<Vec<serde_json::Value>>,
    /// 是否还有更多。
    #[serde(default)]
    pub has_more: bool,
    /// 游标信息。
    #[serde(default)]
    pub info: Option<serde_json::Value>,
}

/// `/x/v2/medialist/resource/list` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaListParams {
    r#type: String,
    biz_id: String,
    oid: Option<u64>,
    otype: Option<u32>,
    page_size: u32,
    tid: u32,
}

impl MediaListParams {
    /// 创建播单列表参数。
    ///
    /// `type` 是列表业务类型，`biz_id` 是业务 id
    /// （如稍后再看的 `media_id` 或收藏夹 mlid）。
    ///
    /// # Errors
    ///
    /// 业务类型或 id 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(r#type: impl Into<String>, biz_id: impl Into<String>) -> BpiResult<Self> {
        let r#type = r#type.into();
        let biz_id = biz_id.into();
        if r#type.trim().is_empty() || biz_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "biz_id",
                "type and biz_id must not be empty",
            ));
        }

        Ok(Self {
            r#type,
            biz_id,
            oid: None,
            otype: None,
            page_size: 20,
            tid: 0,
        })
    }

    /// 定位到当前资源（游标起点）。
    pub fn oid(mut self, oid: u64, otype: u32) -> Self {
        self.oid = Some(oid);
        self.otype = Some(otype);
        self
    }

    /// 指定每页条数。
    ///
    /// # Errors
    ///
    /// 条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page_size(mut self, page_size: u32) -> BpiResult<Self> {
        if page_size == 0 {
            return Err(BpiError::invalid_parameter(
                "ps",
                "page size must be positive",
            ));
        }

        self.page_size = page_size;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("mobi_app", "web".to_string()),
            ("type", self.r#type.clone()),
            ("biz_id", self.biz_id.clone()),
            ("ps", self.page_size.to_string()),
            ("direction", "false".to_string()),
            ("desc", "true".to_string()),
            ("sort_field", "1".to_string()),
            ("tid", self.tid.to_string()),
            ("with_current", "false".to_string()),
        ];
        if let Some(oid) = self.oid {
            pairs.push(("oid", oid.to_string()));
        }
        if let Some(otype) = self.otype {
            pairs.push(("otype", otype.to_string()));
        }
        pairs
    }
}

/// `/x/v1/medialist/history` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaListHistoryParams {
    oid: u64,
    upper_mid: u64,
    desc: bool,
}

impl MediaListHistoryParams {
    /// 创建播单历史记录参数。
    ///
    /// # Errors
    ///
    /// 稿件 id 或 UP 主 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(oid: u64, upper_mid: u64) -> BpiResult<Self> {
        if oid == 0 {
            return Err(BpiError::invalid_parameter("oid", "id must be non-zero"));
        }
        if upper_mid == 0 {
            return Err(BpiError::invalid_parameter(
                "upper_mid",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            oid,
            upper_mid,
            desc: false,
        })
    }

    /// 设置排序方向。
    pub fn desc(mut self, desc: bool) -> Self {
        self.desc = desc;
        self
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("desc", u8::from(self.desc).to_string()),
            ("oid", self.oid.to_string()),
            ("upper_mid", self.upper_mid.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 空间收藏夹概览参数（APP 端接口，无需 APP 签名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceFavParams {
    up_mid: Mid,
}

impl SpaceFavParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(up_mid: Mid) -> Self {
        Self { up_mid }
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("up_mid", self.up_mid.to_string()),
            ("build", "8430300".to_string()),
            ("version", "8.43.0".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("channel", "master".to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            (
                "statistics",
                r#"{"appId":169,"platform":3,"version":"8.43.0","abtest":""}"#.to_string(),
            ),
        ]
    }
}

impl<'a> FavClient<'a> {
    /// 获取播单（稍后再看/收藏夹）视频列表。
    pub async fn media_list(&self, params: MediaListParams) -> BpiResult<MediaListData> {
        self.client
            .get(MEDIA_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("fav.media_list")
            .await
    }

    /// 上报播单观看历史位置。
    pub async fn media_list_history(&self, params: MediaListHistoryParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(MEDIA_LIST_HISTORY_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.media_list_history")
            .await
            .map(|_| ())
    }

    /// 获取用户空间收藏夹概览（APP 端接口）。
    pub async fn space_fav(&self, params: SpaceFavParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(FOLDER_SPACE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("fav.space_fav")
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
    fn media_list_params_reject_blank_biz_id() {
        assert!(MediaListParams::new("1", " ").is_err());
    }

    #[test]
    fn media_list_params_include_web_defaults() -> BpiResult<()> {
        let pairs = MediaListParams::new("3", "2002")?.query_pairs();

        assert!(pairs.contains(&("mobi_app", "web".to_string())));
        assert!(pairs.contains(&("desc", "true".to_string())));
        assert!(pairs.contains(&("tid", "0".to_string())));
        Ok(())
    }

    #[test]
    fn media_list_params_include_cursor_when_set() -> BpiResult<()> {
        let pairs = MediaListParams::new("3", "2002")?
            .oid(12345, 2)
            .page_size(30)?
            .query_pairs();

        assert!(pairs.contains(&("oid", "12345".to_string())));
        assert!(pairs.contains(&("otype", "2".to_string())));
        assert!(pairs.contains(&("ps", "30".to_string())));
        Ok(())
    }

    #[test]
    fn media_list_history_params_reject_zero_upper_mid() -> BpiResult<()> {
        assert!(MediaListHistoryParams::new(1, 0).is_err());
        Ok(())
    }

    #[test]
    fn space_fav_params_use_app_defaults() -> BpiResult<()> {
        let pairs = SpaceFavParams::new(mid()?).query_pairs();

        assert!(pairs.contains(&("mobi_app", "android".to_string())));
        assert!(pairs.contains(&("version", "8.43.0".to_string())));
        Ok(())
    }

    #[test]
    fn media_list_endpoints_match_documented_urls() {
        assert_eq!(
            MEDIA_LIST_ENDPOINT,
            "https://api.bilibili.com/x/v2/medialist/resource/list"
        );
        assert_eq!(
            FOLDER_SPACE_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/folder/space"
        );
        assert_eq!(
            MEDIA_LIST_HISTORY_ENDPOINT,
            "https://api.bilibili.com/x/v1/medialist/history"
        );
    }
}
