//! APP 端直播列表、分区、搜索与常用标签接口
//!
//! 参考 PiliPlus `LiveHttp` 的实际调用参数。APP 端接口使用 APP 签名，
//! `appkey`/`ts`/`sign` 由调用方生成并随 query 提交。

use crate::ids::RoomId;
use crate::live::LiveClient;
use crate::login::login_action::app_sms::AppSignParams;
use crate::sign::app::AppSigner;
use crate::{BilibiliRequest, BpiError, BpiResult};

const FEED_INDEX_ENDPOINT: &str = "https://api.live.bilibili.com/xlive/app-interface/v2/index/feed";
const APP_AREA_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/index/getAreaList";
const SEARCH_LIVE_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/search_live";
const SECOND_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/second/getList";
const FAV_TAG_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/second/get_fav_tag";
const SET_FAV_TAG_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/second/set_fav_tag";
const ROOM_AREA_LIST_ENDPOINT: &str = "https://api.live.bilibili.com/room/v1/Area/getList";

/// APP 公共参数的固定值。
///
/// `statistics` 与 PiliPlus `Constants.statisticsApp` 一致（android app 端）。
pub(crate) const APP_BUILD: &str = "8430300";
pub(crate) const APP_VERSION: &str = "8.43.0";
pub(crate) const APP_STATISTICS: &str =
    r#"{"appId":1,"platform":3,"version":"8.43.0","abtest":""}"#;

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
    module_select: bool,
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl LiveFeedIndexParams {
    /// 创建直播首页推荐流参数。
    pub fn new(app_sign: AppSignParams) -> Self {
        Self {
            page: 1,
            module_select: false,
            app_sign,
            access_key: None,
        }
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::page`]、[`Self::module_select`]
    /// 或 [`Self::access_key`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需附加 access_key，请在调用本方法之前使用 [`Self::access_key`]，
    /// 使该参数参与签名。
    pub fn new_signed(signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(AppSignParams::placeholder(signer.appkey(), ts));
        params.sign_with(signer, ts)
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

    /// 控制是否附加 `module_select=1`（分栏展示）。
    ///
    /// 与 PiliPlus `liveFeedIndex` 的 `moduleSelect` 参数一致，
    /// 默认 `false` 时不发送该参数。
    pub fn module_select(mut self, enabled: bool) -> Self {
        self.module_select = enabled;
        self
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
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("device_name", "android".to_string()),
            ("device_type", "0".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ];
        if self.module_select {
            pairs.push(("module_select", "1".to_string()));
        }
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
    access_key: Option<String>,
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
            access_key: None,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::page`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    pub fn new_signed(
        keyword: impl Into<String>,
        kind: LiveSearchKind,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            keyword,
            kind,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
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

    /// 附加搜索账号 access_key。
    ///
    /// 应作为 builder 的最后一步调用（在 [`Self::sign_with`] 之前），
    /// 使该参数参与签名。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("keyword", self.keyword.clone()),
            ("page", self.page.to_string()),
            ("pagesize", "30".to_string()),
            ("type", self.kind.as_query_value().to_string()),
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("s_locale", "zh_CN".to_string()),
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

/// 分区直播列表参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSecondListParams {
    page: u32,
    area_id: Option<u64>,
    parent_area_id: Option<u64>,
    sort_type: Option<String>,
    app_sign: AppSignParams,
    access_key: Option<String>,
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
            access_key: None,
        }
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::page`]、[`Self::areas`] 或
    /// [`Self::sort_type`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需指定分区或排序，请在调用本方法之前使用
    /// [`Self::areas`] / [`Self::sort_type`]，使这些参数参与签名。
    pub fn new_signed(signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(AppSignParams::placeholder(signer.appkey(), ts));
        params.sign_with(signer, ts)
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

    /// 仅指定父分区（不限定子分区），拉取整个父分区下的直播。
    ///
    /// 与 [`Self::areas`] 的区别：`areas` 同时限定子分区，本方法只按父分区
    /// 过滤（`area_id` 缺省，接口返回该父分区所有子分区的直播混排，每条带
    /// `area_v2_name` 标注子分区）。
    pub fn parent_area(mut self, parent_area_id: u64) -> Self {
        self.parent_area_id = Some(parent_area_id);
        self
    }

    /// 指定排序方式。
    pub fn sort_type(mut self, sort_type: impl Into<String>) -> Self {
        self.sort_type = Some(sort_type.into());
        self
    }

    /// 附加分区列表账号 access_key。
    ///
    /// 应作为 builder 的最后一步调用（在 [`Self::sign_with`] 之前），
    /// 使该参数参与签名。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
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
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("device_name", "android".to_string()),
            ("device_type", "0".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("https_url_req", "1".to_string()),
            ("network", "wifi".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("scale", "2".to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ];
        if let Some(access_key) = &self.access_key {
            pairs.push(("access_key", access_key.clone()));
        }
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

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// `sign` 基于当前完整参数集计算，调用后修改字段不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    pub fn new_signed(
        tags: impl IntoIterator<Item = u64>,
        access_key: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            tags,
            access_key,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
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
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
}

/// 直播分区列表（getAreaList）参数。
///
/// 与 PiliPlus `LiveHttp.liveAreaList` 一致，仅包含公共参数与可选的
/// `access_key`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveAreaListParams {
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl LiveAreaListParams {
    /// 创建直播分区列表参数。
    pub fn new(app_sign: AppSignParams) -> Self {
        Self {
            app_sign,
            access_key: None,
        }
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::access_key`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需附加 access_key，请在调用本方法之前使用 [`Self::access_key`]，
    /// 使该参数参与签名。
    pub fn new_signed(signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(AppSignParams::placeholder(signer.appkey(), ts));
        params.sign_with(signer, ts)
    }

    /// 附加分区列表账号 access_key（可选）。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("s_locale", "zh_CN".to_string()),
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

/// 常用（收藏）分区标签查询（get_fav_tag）参数。
///
/// 与 PiliPlus `LiveHttp.getLiveFavTag` 一致，仅包含公共参数与可选的
/// `access_key`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveFavTagListParams {
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl LiveFavTagListParams {
    /// 创建常用分区标签查询参数。
    pub fn new(app_sign: AppSignParams) -> Self {
        Self {
            app_sign,
            access_key: None,
        }
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::access_key`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需附加 access_key，请在调用本方法之前使用 [`Self::access_key`]，
    /// 使该参数参与签名。
    pub fn new_signed(signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(AppSignParams::placeholder(signer.appkey(), ts));
        params.sign_with(signer, ts)
    }

    /// 附加标签列表账号 access_key（可选）。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("s_locale", "zh_CN".to_string()),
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

/// 直播间分区列表（Area/getList）参数。
///
/// 与 PiliPlus `LiveHttp.liveRoomAreaList` 一致：`parent_id` 指定父分区，
/// `need_entrance`/`source_id` 为固定值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveRoomAreaListParams {
    parent_id: u64,
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl LiveRoomAreaListParams {
    /// 使用父分区 id 创建参数。
    ///
    /// # Errors
    ///
    /// `parent_id` 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(parent_id: u64, app_sign: AppSignParams) -> BpiResult<Self> {
        if parent_id == 0 {
            return Err(BpiError::invalid_parameter(
                "parent_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            parent_id,
            app_sign,
            access_key: None,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::access_key`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需附加 access_key，请在调用本方法之前使用 [`Self::access_key`]，
    /// 使该参数参与签名。
    pub fn new_signed(parent_id: u64, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(parent_id, AppSignParams::placeholder(signer.appkey(), ts))?;
        params.sign_with(signer, ts)
    }

    /// 附加分区列表账号 access_key（可选）。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("build", APP_BUILD.to_string()),
            ("version", APP_VERSION.to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("actionKey", "appkey".to_string()),
            ("channel", "master".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("device", "android".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("need_entrance", "1".to_string()),
            ("parent_id", self.parent_id.to_string()),
            ("source_id", "2".to_string()),
            ("s_locale", "zh_CN".to_string()),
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
    pub async fn area_list_app(&self, params: LiveAreaListParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(APP_AREA_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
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
    pub async fn fav_tag(&self, params: LiveFavTagListParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(FAV_TAG_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.fav_tag")
            .await
    }

    /// 获取直播间分区列表。
    pub async fn room_area_list(
        &self,
        params: LiveRoomAreaListParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(ROOM_AREA_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.room_area_list")
            .await
    }

    /// 设置常用（收藏）分区标签。
    ///
    /// 与 PiliPlus `setLiveFavTag` 一致，参数以 form-url-encoded 形式放入
    /// POST body（而非 query string）。
    pub async fn set_fav_tag(&self, params: LiveFavTagParams) -> BpiResult<()> {
        self.client
            .post(SET_FAV_TAG_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.query_pairs())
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
        assert!(pairs.contains(&("actionKey", "appkey".to_string())));
        assert!(pairs.contains(&("channel", "master".to_string())));
        assert!(pairs.contains(&("c_locale", "zh_CN".to_string())));
        assert!(pairs.contains(&("device_name", "android".to_string())));
        assert!(pairs.contains(&("disable_rcmd", "0".to_string())));
        assert!(pairs.contains(&("s_locale", "zh_CN".to_string())));
        assert!(pairs.contains(&("appkey", "dfca71928277209b".to_string())));
        Ok(())
    }

    #[test]
    fn feed_index_params_optional_module_select() -> BpiResult<()> {
        let pairs = LiveFeedIndexParams::new(app_sign()?)
            .module_select(true)
            .query_pairs();

        assert!(pairs.contains(&("module_select", "1".to_string())));
        Ok(())
    }

    #[test]
    fn search_params_include_public_app_params() -> BpiResult<()> {
        let params =
            LiveSearchParams::new("bilibili", LiveSearchKind::Room, app_sign()?)?.access_key("ak");
        let pairs = params.query_pairs();

        assert!(pairs.contains(&("actionKey", "appkey".to_string())));
        assert!(pairs.contains(&("channel", "master".to_string())));
        assert!(pairs.contains(&("c_locale", "zh_CN".to_string())));
        assert!(pairs.contains(&("access_key", "ak".to_string())));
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
        assert!(pairs.contains(&("https_url_req", "1".to_string())));
        assert!(pairs.contains(&("network", "wifi".to_string())));
        assert!(pairs.contains(&("scale", "2".to_string())));
        assert!(pairs.contains(&("device_type", "0".to_string())));
        assert!(pairs.contains(&("s_locale", "zh_CN".to_string())));
        Ok(())
    }

    #[test]
    fn second_list_params_optional_access_key() -> BpiResult<()> {
        let pairs = LiveSecondListParams::new(app_sign()?)
            .access_key("ak")
            .query_pairs();

        assert!(pairs.contains(&("access_key", "ak".to_string())));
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
    fn set_fav_tag_params_include_public_app_params() -> BpiResult<()> {
        let params = LiveFavTagParams::new([1, 2], "ak", app_sign()?)?;
        let pairs = params.query_pairs();

        assert!(pairs.contains(&("actionKey", "appkey".to_string())));
        assert!(pairs.contains(&("channel", "master".to_string())));
        assert!(pairs.contains(&("c_locale", "zh_CN".to_string())));
        assert!(pairs.contains(&("s_locale", "zh_CN".to_string())));
        Ok(())
    }

    #[test]
    fn live_feed_endpoints_match_documented_urls() {
        assert_eq!(
            FEED_INDEX_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-interface/v2/index/feed"
        );
        assert_eq!(
            APP_AREA_LIST_ENDPOINT,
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
        assert_eq!(
            ROOM_AREA_LIST_ENDPOINT,
            "https://api.live.bilibili.com/room/v1/Area/getList"
        );
    }

    #[test]
    fn feed_index_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveFeedIndexParams::new_signed(&signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn search_live_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveSearchParams::new_signed("bilibili", LiveSearchKind::Room, &signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn second_list_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveSecondListParams::new_signed(&signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn fav_tag_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveFavTagParams::new_signed([1, 2], "ak", &signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn area_list_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveAreaListParams::new_signed(&signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn fav_tag_list_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveFavTagListParams::new_signed(&signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn area_list_access_key_participates_in_signature() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let with_key = LiveAreaListParams::new_signed(&signer, ts)?
            .access_key("ak")
            .sign_with(&signer, ts)?;
        let without_key = LiveAreaListParams::new_signed(&signer, ts)?;

        assert_ne!(with_key.app_sign.sign, without_key.app_sign.sign);
        Ok(())
    }

    #[test]
    fn room_area_list_params_include_fixed_values() -> BpiResult<()> {
        let pairs = LiveRoomAreaListParams::new(1, app_sign()?)?.query_pairs();

        assert!(pairs.contains(&("need_entrance", "1".to_string())));
        assert!(pairs.contains(&("source_id", "2".to_string())));
        assert!(pairs.contains(&("parent_id", "1".to_string())));
        assert!(pairs.contains(&("actionKey", "appkey".to_string())));
        Ok(())
    }

    #[test]
    fn room_area_list_params_reject_zero_parent() -> BpiResult<()> {
        assert!(LiveRoomAreaListParams::new(0, app_sign()?).is_err());
        Ok(())
    }

    #[test]
    fn room_area_list_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveRoomAreaListParams::new_signed(1, &signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }
}
