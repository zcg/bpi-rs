//! APP 端直播列表、分区、搜索与常用标签接口
//!
//! 参考 PiliPlus `LiveHttp` 的实际调用参数。APP 端接口使用 APP 签名，
//! `appkey`/`ts`/`sign` 由调用方生成并随 query 提交。

use crate::ids::RoomId;
use crate::live::LiveClient;
use crate::login::login_action::app_sms::AppSignParams;
use crate::{BilibiliRequest, BpiError, BpiResult};

const FEED_INDEX_ENDPOINT: &str = "https://api.live.bilibili.com/xlive/app-interface/v2/index/feed";
const AREA_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/index/getAreaList";
const SEARCH_LIVE_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/search_live";
const SECOND_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/second/getList";
const FAV_TAG_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/second/get_fav_tag";
const SET_FAV_TAG_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/second/set_fav_tag";

/// APP 公共参数的固定值。
const APP_BUILD: &str = "8430300";
const APP_VERSION: &str = "8.43.0";
const APP_STATISTICS: &str = r#"{"appId":5,"platform":3,"version":"2.0.1","abtest":""}"#;

/// 直播搜索类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveSearchKind {
    /// 直播间。
    Room,
    /// 主播。
    User,
}

impl LiveSearchKind {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::User => "user",
        }
    }
}

/// 直播首页推荐流参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveFeedIndexParams {
    page: u32,
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl LiveFeedIndexParams {
    /// 创建直播首页推荐流参数。
    pub fn new(app_sign: AppSignParams) -> Self {
        Self {
            page: 1,
            app_sign,
            access_key: None,
        }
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

    /// 附加推荐账号 access_key。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("page", self.page.to_string()),
            ("fnval", "912".to_string()),
            ("https_url_req", "1".to_string()),
            ("network", "wifi".to_string()),
            ("scale", "2".to_string()),
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ];
        if let Some(access_key) = &self.access_key {
            pairs.push(("access_key", access_key.clone()));
        }
        pairs
    }
}

/// 直播搜索参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSearchParams {
    keyword: String,
    kind: LiveSearchKind,
    page: u32,
    app_sign: AppSignParams,
}

impl LiveSearchParams {
    /// 创建直播搜索参数。
    ///
    /// # Errors
    ///
    /// 关键词为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        keyword: impl Into<String>,
        kind: LiveSearchKind,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let keyword = keyword.into();
        if keyword.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "keyword",
                "keyword must not be empty",
            ));
        }

        Ok(Self {
            keyword,
            kind,
            page: 1,
            app_sign,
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

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("keyword", self.keyword.clone()),
            ("page", self.page.to_string()),
            ("pagesize", "30".to_string()),
            ("type", self.kind.as_query_value().to_string()),
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
}

/// 分区直播列表参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSecondListParams {
    page: u32,
    area_id: Option<u64>,
    parent_area_id: Option<u64>,
    sort_type: Option<String>,
    app_sign: AppSignParams,
}

impl LiveSecondListParams {
    /// 创建分区直播列表参数。
    pub fn new(app_sign: AppSignParams) -> Self {
        Self {
            page: 1,
            area_id: None,
            parent_area_id: None,
            sort_type: None,
            app_sign,
        }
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

    /// 指定分区筛选。
    pub fn areas(mut self, area_id: u64, parent_area_id: u64) -> Self {
        self.area_id = Some(area_id);
        self.parent_area_id = Some(parent_area_id);
        self
    }

    /// 指定排序方式。
    pub fn sort_type(mut self, sort_type: impl Into<String>) -> Self {
        self.sort_type = Some(sort_type.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("page", self.page.to_string()),
            ("page_size", "20".to_string()),
            ("module_select", "0".to_string()),
            ("tag_version", "1".to_string()),
            ("qn", "0".to_string()),
            ("fnval", "912".to_string()),
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ];
        if let Some(area_id) = self.area_id {
            pairs.push(("area_id", area_id.to_string()));
        }
        if let Some(parent_area_id) = self.parent_area_id {
            pairs.push(("parent_area_id", parent_area_id.to_string()));
        }
        if let Some(sort_type) = &self.sort_type {
            pairs.push(("sort_type", sort_type.clone()));
        }
        pairs
    }
}

/// 常用分区标签设置参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveFavTagParams {
    tags: Vec<u64>,
    app_sign: AppSignParams,
    access_key: String,
}

impl LiveFavTagParams {
    /// 使用分区标签 ID 列表创建参数。
    ///
    /// # Errors
    ///
    /// 列表为空或 access_key 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        tags: impl IntoIterator<Item = u64>,
        access_key: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let tags: Vec<u64> = tags.into_iter().collect();
        let access_key = access_key.into();
        if tags.is_empty() {
            return Err(BpiError::invalid_parameter(
                "tags",
                "at least one tag id is required",
            ));
        }
        if access_key.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "access_key",
                "value must not be empty",
            ));
        }

        Ok(Self {
            tags,
            app_sign,
            access_key,
        })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "tags",
                self.tags
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("access_key", self.access_key.clone()),
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
}

impl<'a> LiveClient<'a> {
    /// 获取 APP 端直播首页推荐流。
    pub async fn feed_index(&self, params: LiveFeedIndexParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(FEED_INDEX_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.feed_index")
            .await
    }

    /// 获取 APP 端直播分区列表。
    pub async fn area_list_app(&self, app_sign: AppSignParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(AREA_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("build", APP_BUILD.to_string()),
                ("version", APP_VERSION.to_string()),
                ("mobi_app", "android".to_string()),
                ("platform", "android".to_string()),
                ("statistics", APP_STATISTICS.to_string()),
                ("appkey", app_sign.appkey),
                ("ts", app_sign.ts.to_string()),
                ("sign", app_sign.sign),
            ])
            .send_bpi_payload("live.area_list_app")
            .await
    }

    /// 搜索直播间或主播。
    pub async fn search_live(&self, params: LiveSearchParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(SEARCH_LIVE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.search_live")
            .await
    }

    /// 获取分区直播列表。
    pub async fn second_list(&self, params: LiveSecondListParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(SECOND_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.second_list")
            .await
    }

    /// 获取常用（收藏）分区标签。
    pub async fn fav_tag(&self, app_sign: AppSignParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(FAV_TAG_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("build", APP_BUILD.to_string()),
                ("version", APP_VERSION.to_string()),
                ("mobi_app", "android".to_string()),
                ("platform", "android".to_string()),
                ("statistics", APP_STATISTICS.to_string()),
                ("appkey", app_sign.appkey),
                ("ts", app_sign.ts.to_string()),
                ("sign", app_sign.sign),
            ])
            .send_bpi_payload("live.fav_tag")
            .await
    }

    /// 设置常用（收藏）分区标签。
    pub async fn set_fav_tag(&self, params: LiveFavTagParams) -> BpiResult<()> {
        self.client
            .post(SET_FAV_TAG_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("live.set_fav_tag")
            .await
            .map(|_| ())
    }

    /// 占位方法：确保 RoomId 类型在本模块被引用（供 RoomId 相关直播接口使用）。
    #[doc(hidden)]
    pub fn _room_id_placeholder(_room_id: RoomId) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_sign() -> BpiResult<AppSignParams> {
        AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")
    }

    #[test]
    fn feed_index_params_include_app_defaults() -> BpiResult<()> {
        let pairs = LiveFeedIndexParams::new(app_sign()?).query_pairs();

        assert!(pairs.contains(&("fnval", "912".to_string())));
        assert!(pairs.contains(&("mobi_app", "android".to_string())));
        assert!(pairs.contains(&("appkey", "dfca71928277209b".to_string())));
        Ok(())
    }

    #[test]
    fn search_params_reject_blank_keyword() -> BpiResult<()> {
        assert!(LiveSearchParams::new(" ", LiveSearchKind::Room, app_sign()?).is_err());
        Ok(())
    }

    #[test]
    fn second_list_params_include_fixed_values() -> BpiResult<()> {
        let pairs = LiveSecondListParams::new(app_sign()?).query_pairs();

        assert!(pairs.contains(&("module_select", "0".to_string())));
        assert!(pairs.contains(&("fnval", "912".to_string())));
        Ok(())
    }

    #[test]
    fn second_list_params_reject_zero_page() -> BpiResult<()> {
        assert!(LiveSecondListParams::new(app_sign()?).page(0).is_err());
        Ok(())
    }

    #[test]
    fn fav_tag_params_reject_empty_tags() -> BpiResult<()> {
        assert!(LiveFavTagParams::new(Vec::<u64>::new(), "ak", app_sign()?).is_err());
        Ok(())
    }

    #[test]
    fn live_feed_endpoints_match_documented_urls() {
        assert_eq!(
            FEED_INDEX_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-interface/v2/index/feed"
        );
        assert_eq!(
            AREA_LIST_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-interface/v2/index/getAreaList"
        );
        assert_eq!(
            SEARCH_LIVE_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-interface/v2/search_live"
        );
        assert_eq!(
            SECOND_LIST_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-interface/v2/second/getList"
        );
    }
}
