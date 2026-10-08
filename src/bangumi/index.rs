//! 番剧索引、排行、剧集点评与追番状态接口
//!
//! 参考 PiliPlus `PgcHttp` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::bangumi::BangumiClient;
use crate::ids::{EpisodeId, MediaId, SeasonId};
use crate::{BilibiliRequest, BpiError, BpiResult};

const INDEX_RESULT_ENDPOINT: &str = "https://api.bilibili.com/pgc/season/index/result";
const INDEX_CONDITION_ENDPOINT: &str = "https://api.bilibili.com/pgc/season/index/condition";
const PGC_RANK_ENDPOINT: &str = "https://api.bilibili.com/pgc/web/rank/list";
const SEASON_RANK_ENDPOINT: &str = "https://api.bilibili.com/pgc/season/rank/web/list";
const SEASON_STATUS_ENDPOINT: &str = "https://api.bilibili.com/pgc/view/web/season/user/status";
const EPISODE_INFO_ENDPOINT: &str = "https://api.bilibili.com/pgc/season/episode/web/info";
const FOLLOW_STATUS_UPDATE_ENDPOINT: &str = "https://api.bilibili.com/pgc/web/follow/status/update";
const REVIEW_SHORT_LIST_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/short/list";
const REVIEW_LONG_LIST_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/long/list";
const REVIEW_SHORT_POST_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/short/post";
const REVIEW_SHORT_MODIFY_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/short/modify";
const REVIEW_SHORT_DEL_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/short/del";
const REVIEW_LIKE_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/action/like";
const REVIEW_DISLIKE_ENDPOINT: &str = "https://api.bilibili.com/pgc/review/action/dislike";

/// `/pgc/season/index/result` 返回的载荷。
///
/// 条目结构随筛选维度变化，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiIndexResult {
    /// 是否还有更多。
    #[serde(default)]
    pub has_next: i32,
    /// 结果条目。
    #[serde(default)]
    pub list: Vec<BangumiIndexItem>,
    /// 结果总数。
    #[serde(default)]
    pub total: i64,
    /// 当前页码。
    #[serde(default)]
    pub num: i64,
    /// 每页条数。
    #[serde(default)]
    pub size: i64,
}

/// PGC 索引里的一条（番剧 / 影视库的一个条目）。
///
/// 字段形状来自 2026-10-07 对
/// `/pgc/season/index/result?st=1&order=3&...&season_type=1&type=1` 的实测。
///
/// ⚠️ 与 [`crate::bangumi::index::BangumiRankItem`]（`/pgc/web/rank/list` 的
/// 条目）是**两个接口的两套字段**：
/// - 榜单条目有 `rating`（"8.8分"）与 `stat`（播放/追番数）；
/// - 索引条目有 `order`（"1770.5万追番"这种**已格式化的排序依据文本**）、
///   `index_show`（"更新至第 N 话"）与 `badge`。
///
/// 索引接口**没有评分**，所以番剧/影视库页的角标用 `badge`（「大会员」「独家」）
/// 或 `index_show`，不要照榜单那套写 `rating`。
///
/// 保留 `inner` 兜底：B站会加字段，`flatten` 到 `Value` 能让调用方在不升级本
/// crate 的情况下先用上。
///
/// # ⚠️ 为什么它是**独立于榜单**的正解
///
/// PiliNara 的番剧/影视页（`pages/pgc/controller.dart`）用的是**索引**而不是
/// 榜单：`PgcHttp.pgcIndex(page:, indexType:)` → `/pgc/season/index/result`，
/// 番剧 `index_type` 缺省、影视 `index_type=102`。实测番剧库 4274 部、
/// 影视库 12660 部，**能翻页**；而榜单只有 99/48 条且按热度截断。
/// 早期版本错用了榜单，表现是"页面上只有一小撮内容，跟 PiliNara 对不上"。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiIndexItem {
    /// 标题。
    #[serde(default)]
    pub title: String,
    /// 竖版封面（`http://`）。
    #[serde(default)]
    pub cover: String,
    /// 剧集 ID（进详情页用）。
    #[serde(default)]
    pub season_id: i64,
    /// 角标：「大会员」「独家」等。
    #[serde(default)]
    pub badge: Option<String>,
    /// 角标附加类型（实测可能是 `"vip"` / `"default"` 等，仅作样式区分用）。
    #[serde(default)]
    pub badge_type: Option<i32>,
    /// 更新信息，如「更新至第 12 话」（**索引接口直接给现成文本**）。
    #[serde(default)]
    pub index_show: Option<String>,
    /// 排序依据的**已格式化文本**，如「1770.5万追番」（`order=3` 时）。
    ///
    /// ⚠️ 它是字符串不是数字：B站已经在服务端格式化好了（"1770.5万"）。想在
    /// 本地排序/比较的话拿不到原值——需要数值就得换 `order` 参数再解析，
    /// 本项目只展示，直接用。
    #[serde(default)]
    pub order: Option<String>,
    /// 链接（`https://www.bilibili.com/bangumi/play/ss...`）。
    #[serde(default)]
    pub link: Option<String>,
    /// 媒体 ID（`md...`）。
    #[serde(default)]
    pub media_id: Option<i64>,
    /// 是否已完结（1/0）。
    #[serde(default)]
    pub is_finish: Option<i32>,
    /// 更新到第几话（数值，可能缺省）。
    #[serde(default)]
    pub episodes: Option<i64>,
    /// 全量字段兜底（B站会给索引条目加 `styles` / `areas` 等筛选维度字段）。
    #[serde(flatten)]
    pub inner: serde_json::Value,
}

/// `/pgc/web/rank/list` 与 `/pgc/season/rank/web/list` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiRankResult {
    /// 榜单条目（实测 `season_type=1` 返回 99 条）。
    #[serde(default)]
    pub list: Vec<BangumiRankItem>,
    /// 备注文本（实测恒为空串，调用方别当数据用）。
    #[serde(default)]
    pub note: String,
}

/// PGC 榜单条目。
///
/// 2026-10-07 补全字段：原先整条塞在 `Vec<Value>` 里，调用方拿不到任何
/// 编译期帮助。字段形状来自对 `/pgc/web/rank/list?season_type=1` 的实测。
///
/// 保留 [`BangumiRankItem::inner`] 兜底 —— B站会加字段（实测已出现
/// `ss_horizontal_cover` / `icon_font` 这类横向卡专用字段），`flatten` 到
/// `Value` 能让调用方在不升级本 crate 的情况下先用上。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BangumiRankItem {
    /// 剧集标题（如「名侦探柯南（中配）」）。
    pub title: String,
    /// 竖版封面（`http://`）。
    pub cover: String,
    /// 横版封面（`https://`）—— 横向卡片该用它，`cover` 会被拉成竖条。
    #[serde(default)]
    pub ss_horizontal_cover: Option<String>,
    /// season_id（跳详情页用这个）。
    pub season_id: i64,
    /// 名次（1 起）。
    #[serde(default)]
    pub rank: i64,
    /// 评分，形如 `"8.8分"`（**带「分」字**，不是纯数字）。
    #[serde(default)]
    pub rating: Option<String>,
    /// 更新信息（封面 + `index_show` 如「更新至第1275话」）。
    #[serde(default)]
    pub new_ep: Option<BangumiRankNewEp>,
    /// 计数。
    #[serde(default)]
    pub stat: Option<BangumiRankStat>,
    /// 角标文字（如「大会员」「独家」）。
    #[serde(default)]
    pub badge: Option<String>,
    /// 角标配色（`bg_color` / `text` / `bg_color_night`）。
    #[serde(default)]
    pub badge_info: Option<BangumiRankBadgeInfo>,
    /// 播放量图标文本（形如「21.8亿」，已格式化好）。
    #[serde(default)]
    pub icon_font: Option<BangumiRankIconFont>,
    /// 版权标记（实测恒为 `"bilibili"`）。
    #[serde(default)]
    pub copyright: Option<String>,
    /// 全量字段兜底（见类型文档）。
    #[serde(flatten)]
    pub inner: serde_json::Value,
}

/// 更新信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BangumiRankNewEp {
    #[serde(default)]
    pub cover: String,
    /// 形如「更新至第1275话」。
    #[serde(default)]
    pub index_show: String,
}

/// PGC 榜单计数。
///
/// ⚠️ **字段并非每个 `season_type` 都齐**：实测 `season_type=1` 只给
/// `view` / `danmaku` / `follow` / `series_follow`，没有 `coin` / `reply`
/// （那是普通视频的计数）。所以除 `view` 外全部是 `Option`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BangumiRankStat {
    /// 播放量。
    #[serde(default)]
    pub view: i64,
    /// 弹幕数。
    #[serde(default)]
    pub danmaku: Option<i64>,
    /// 追番数。
    #[serde(default)]
    pub follow: Option<i64>,
    /// 系列追番数。
    #[serde(default)]
    pub series_follow: Option<i64>,
}

/// 角标配色。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BangumiRankBadgeInfo {
    /// 浅色底。
    #[serde(default)]
    pub bg_color: String,
    /// 深色底（`#D44E7D` 这类）。
    #[serde(default)]
    pub bg_color_night: String,
    /// 角标文字。
    #[serde(default)]
    pub text: String,
}

/// 播放量图标文本。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BangumiRankIconFont {
    /// 图标名（如 `playdata-square-line@500`）。
    #[serde(default)]
    pub name: String,
    /// 已格式化的播放量（如「21.8亿」）。
    #[serde(default)]
    pub text: String,
}

/// `/pgc/view/web/season/user/status` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiUserStatus {
    /// 是否已追番。
    #[serde(default)]
    pub follow: i32,
    /// 追番状态：1 想看、2 在看、3 看过。
    #[serde(default)]
    pub follow_status: i32,
    /// 是否已付费。
    #[serde(default)]
    pub pay: i32,
    /// 是否为大会员。
    #[serde(default)]
    pub vip_info: Option<serde_json::Value>,
    /// 观看进度。
    #[serde(default)]
    pub progress: Option<serde_json::Value>,
}

/// 剧集点评列表载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiReviewList {
    /// 点评条目。
    #[serde(default)]
    pub list: Vec<serde_json::Value>,
    /// 下一页游标。
    #[serde(default)]
    pub next: Option<serde_json::Value>,
    /// 点评总数。
    #[serde(default)]
    pub total: i64,
}

/// 番剧索引的剧集类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BangumiSeasonType {
    /// 番剧。
    #[default]
    Anime,
    /// 电影。
    Movie,
    /// 纪录片。
    Documentary,
    /// 国创。
    ChineseAnime,
    /// 电视剧。
    TvSeries,
    /// 综艺。
    Variety,
}

impl BangumiSeasonType {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::Anime => "1",
            Self::Movie => "2",
            Self::Documentary => "3",
            Self::ChineseAnime => "4",
            Self::TvSeries => "5",
            Self::Variety => "7",
        }
    }
}

/// `/pgc/season/index/result` 的参数。
///
/// 使用 PiliPlus 默认筛选：全部版本、全部地区、全部状态，按追番人数排序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BangumiIndexParams {
    season_type: BangumiSeasonType,
    page: u32,
    /// 索引类型。番剧缺省（`None`），影视用 `102`。
    ///
    /// ⚠️ 这是 PiliNara 的用法（`pages/pgc/controller.dart`：
    /// `indexType = tabType == HomeTabType.cinema ? 102 : null`），也是"番剧页
    /// 与影视页内容不同"的关键：不带这个参数时 `season_type=1` 只会返回番剧。
    /// 实测影视 `index_type=102` 返回 12660 部（而番剧缺省 4274 部）。
    index_type: Option<i32>,
}

impl BangumiIndexParams {
    /// 使用剧集类型创建参数（番剧语义：`index_type` 缺省）。
    pub fn new(season_type: BangumiSeasonType) -> Self {
        Self {
            season_type,
            page: 1,
            index_type: None,
        }
    }

    /// 指定索引类型（影视传 `102`）。
    ///
    /// 传 `None` 等于不传该查询参数（与 [`Self::new`] 同义），保留这个入口是
    /// 为了让"番剧缺省 / 影视 102"这个分叉在调用处显式可见，而不是靠省略。
    pub fn index_type(mut self, index_type: Option<i32>) -> Self {
        self.index_type = index_type;
        self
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
        let mut pairs = vec![
            ("st", "1".to_string()),
            ("order", "3".to_string()),
            ("season_version", "-1".to_string()),
            ("spoken_language_type", "-1".to_string()),
            ("area", "-1".to_string()),
            ("is_finish", "-1".to_string()),
            ("copyright", "-1".to_string()),
            ("season_status", "-1".to_string()),
            ("season_month", "-1".to_string()),
            ("year", "-1".to_string()),
            ("style_id", "-1".to_string()),
            ("sort", "0".to_string()),
            ("season_type", self.season_type.as_query_value().to_string()),
            ("type", "1".to_string()),
            ("pagesize", "20".to_string()),
            ("page", self.page.to_string()),
        ];
        // 只在有值时发这个参数：`index_type=`（空串）与不带它是**两种不同请求**
        // （实测空串会让服务端按缺省处理，但没必要冒这个险）。
        if let Some(index_type) = self.index_type {
            pairs.push(("index_type", index_type.to_string()));
        }
        pairs
    }
}

/// PGC 排行榜参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BangumiRankParams {
    season_type: BangumiSeasonType,
    day: u8,
}

impl BangumiRankParams {
    /// 使用剧集类型创建参数，统计最近 3 天。
    pub fn new(season_type: BangumiSeasonType) -> Self {
        Self {
            season_type,
            day: 3,
        }
    }

    /// 指定统计天数。
    ///
    /// # Errors
    ///
    /// 天数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn day(mut self, day: u8) -> BpiResult<Self> {
        if day == 0 {
            return Err(BpiError::invalid_parameter("day", "day must be positive"));
        }

        self.day = day;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("day", self.day.to_string()),
            ("season_type", self.season_type.as_query_value().to_string()),
        ]
    }
}

/// 追番状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BangumiFollowStatus {
    /// 想看。
    WantToWatch,
    /// 在看。
    Watching,
    /// 看过。
    Watched,
}

impl BangumiFollowStatus {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::WantToWatch => "1",
            Self::Watching => "2",
            Self::Watched => "3",
        }
    }
}

/// `/pgc/web/follow/status/update` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BangumiFollowStatusParams {
    season_id: SeasonId,
    status: BangumiFollowStatus,
}

impl BangumiFollowStatusParams {
    /// 使用已验证的 season_id 与目标状态创建参数。
    pub fn new(season_id: SeasonId, status: BangumiFollowStatus) -> Self {
        Self { season_id, status }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("season_id", self.season_id.to_string()),
            ("status", self.status.as_form_value().to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 剧集点评类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BangumiReviewKind {
    /// 短评。
    #[default]
    Short,
    /// 长评。
    Long,
}

/// 剧集点评列表参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BangumiReviewListParams {
    media_id: MediaId,
    kind: BangumiReviewKind,
    sort_by_time: bool,
    cursor: Option<String>,
}

impl BangumiReviewListParams {
    /// 使用剧集 media_id 创建参数。
    pub fn new(media_id: MediaId, kind: BangumiReviewKind) -> Self {
        Self {
            media_id,
            kind,
            sort_by_time: false,
            cursor: None,
        }
    }

    /// 按最新排序（默认按推荐排序）。
    pub fn sort_by_time(mut self, sort_by_time: bool) -> Self {
        self.sort_by_time = sort_by_time;
        self
    }

    /// 设置翻页游标，来自上一页响应的 `next`。
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    fn endpoint(&self) -> &'static str {
        match self.kind {
            BangumiReviewKind::Short => REVIEW_SHORT_LIST_ENDPOINT,
            BangumiReviewKind::Long => REVIEW_LONG_LIST_ENDPOINT,
        }
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("media_id", self.media_id.to_string()),
            ("ps", "20".to_string()),
            (
                "sort",
                if self.sort_by_time { "1" } else { "0" }.to_string(),
            ),
        ];
        if let Some(cursor) = &self.cursor {
            pairs.push(("cursor", cursor.clone()));
        }
        pairs
    }
}

/// 短评内容参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BangumiShortReviewParams {
    media_id: MediaId,
    content: String,
    score: u8,
    review_id: Option<u64>,
    share_feed: bool,
}

impl BangumiShortReviewParams {
    /// 创建短评内容参数。
    ///
    /// # Errors
    ///
    /// 内容为空或评分为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(media_id: MediaId, content: impl Into<String>, score: u8) -> BpiResult<Self> {
        let content = content.into();
        if content.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "content",
                "content must not be empty",
            ));
        }
        if score == 0 {
            return Err(BpiError::invalid_parameter(
                "score",
                "score must be greater than zero",
            ));
        }

        Ok(Self {
            media_id,
            content,
            score,
            review_id: None,
            share_feed: false,
        })
    }

    /// 修改时指定原短评 ID。
    pub fn review_id(mut self, review_id: u64) -> Self {
        self.review_id = Some(review_id);
        self
    }

    /// 发布时同步分享到动态。
    pub fn share_feed(mut self, share_feed: bool) -> Self {
        self.share_feed = share_feed;
        self
    }

    fn base_form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("media_id", self.media_id.to_string()),
            ("score", self.score.to_string()),
            ("content", self.content.clone()),
        ]
    }
}

/// 剧集点评点赞或点踩参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BangumiReviewActionParams {
    media_id: MediaId,
    review_id: u64,
}

impl BangumiReviewActionParams {
    /// 使用剧集 media_id 与点评 ID 创建参数。
    ///
    /// # Errors
    ///
    /// 点评 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(media_id: MediaId, review_id: u64) -> BpiResult<Self> {
        if review_id == 0 {
            return Err(BpiError::invalid_parameter(
                "review_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            media_id,
            review_id,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("media_id", self.media_id.to_string()),
            ("review_type", "2".to_string()),
            ("review_id", self.review_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> BangumiClient<'a> {
    /// 按默认筛选条件浏览番剧索引。
    pub async fn index(&self, params: BangumiIndexParams) -> BpiResult<BangumiIndexResult> {
        self.client
            .get(INDEX_RESULT_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("bangumi.index")
            .await
    }

    /// 获取番剧索引的可用筛选条件。
    pub async fn index_condition(
        &self,
        season_type: BangumiSeasonType,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(INDEX_CONDITION_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("season_type", season_type.as_query_value()), ("type", "1")])
            .send_bpi_payload("bangumi.index_condition")
            .await
    }

    /// 获取 PGC 排行榜。
    pub async fn rank(&self, params: BangumiRankParams) -> BpiResult<BangumiRankResult> {
        self.client
            .get(PGC_RANK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("bangumi.rank")
            .await
    }

    /// 获取 PGC Season 排行榜。
    pub async fn season_rank(&self, params: BangumiRankParams) -> BpiResult<BangumiRankResult> {
        self.client
            .get(SEASON_RANK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("bangumi.season_rank")
            .await
    }

    /// 查询当前账号对剧集的追番、付费与观看进度状态。
    pub async fn user_status(&self, season_id: SeasonId) -> BpiResult<BangumiUserStatus> {
        self.client
            .get(SEASON_STATUS_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("season_id", season_id.to_string())])
            .send_bpi_payload("bangumi.user_status")
            .await
    }

    /// 获取单集信息。
    pub async fn episode_info(&self, ep_id: EpisodeId) -> BpiResult<serde_json::Value> {
        self.client
            .get(EPISODE_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("ep_id", ep_id.to_string())])
            .send_bpi_payload("bangumi.episode_info")
            .await
    }

    /// 更新追番状态（想看/在看/看过）。
    pub async fn update_follow_status(
        &self,
        params: BangumiFollowStatusParams,
    ) -> BpiResult<Option<serde_json::Value>> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FOLLOW_STATUS_UPDATE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload("bangumi.update_follow_status")
            .await
    }

    /// 获取剧集的长评或短评列表。
    pub async fn review_list(
        &self,
        params: BangumiReviewListParams,
    ) -> BpiResult<BangumiReviewList> {
        self.client
            .get(params.endpoint())
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("bangumi.review_list")
            .await
    }

    /// 发布剧集短评。
    pub async fn post_short_review(&self, params: BangumiShortReviewParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let mut form = params.base_form_pairs();
        if params.share_feed {
            form.push(("share_feed", "1".to_string()));
        }
        form.push(("csrf", csrf));

        self.client
            .post(REVIEW_SHORT_POST_ENDPOINT)
            .with_bilibili_headers()
            .form(&form)
            .send_bpi_optional_payload::<serde_json::Value>("bangumi.post_short_review")
            .await
            .map(|_| ())
    }

    /// 修改已发布的剧集短评。
    pub async fn modify_short_review(&self, params: BangumiShortReviewParams) -> BpiResult<()> {
        let review_id = params.review_id.ok_or_else(|| {
            BpiError::invalid_parameter("review_id", "modify requires the original review id")
        })?;
        let csrf = self.client.csrf()?;
        let mut form = params.base_form_pairs();
        form.push(("review_id", review_id.to_string()));
        form.push(("csrf", csrf));

        self.client
            .post(REVIEW_SHORT_MODIFY_ENDPOINT)
            .with_bilibili_headers()
            .form(&form)
            .send_bpi_optional_payload::<serde_json::Value>("bangumi.modify_short_review")
            .await
            .map(|_| ())
    }

    /// 删除已发布的剧集短评。
    pub async fn delete_short_review(&self, params: BangumiReviewActionParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(REVIEW_SHORT_DEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("bangumi.delete_short_review")
            .await
            .map(|_| ())
    }

    /// 点赞剧集点评。
    pub async fn like_review(&self, params: BangumiReviewActionParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(REVIEW_LIKE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("bangumi.like_review")
            .await
            .map(|_| ())
    }

    /// 点踩剧集点评。
    pub async fn dislike_review(&self, params: BangumiReviewActionParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(REVIEW_DISLIKE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("bangumi.dislike_review")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn index_params_apply_default_filters() {
        let pairs = BangumiIndexParams::new(BangumiSeasonType::Anime).query_pairs();

        assert!(pairs.contains(&("season_version", "-1".to_string())));
        assert!(pairs.contains(&("season_type", "1".to_string())));
        assert!(pairs.contains(&("pagesize", "20".to_string())));
    }

    #[test]
    fn index_params_reject_zero_page() {
        assert!(
            BangumiIndexParams::new(BangumiSeasonType::Movie)
                .page(0)
                .is_err()
        );
    }

    #[test]
    fn rank_params_default_to_three_days() {
        assert!(
            BangumiRankParams::new(BangumiSeasonType::ChineseAnime)
                .query_pairs()
                .contains(&("day", "3".to_string()))
        );
    }

    #[test]
    fn follow_status_params_map_status_values() -> BpiResult<()> {
        let params =
            BangumiFollowStatusParams::new(SeasonId::new(1172)?, BangumiFollowStatus::Watched);

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("status", "3".to_string()))
        );
        Ok(())
    }

    #[test]
    fn review_params_switch_endpoint_by_kind() -> BpiResult<()> {
        let media_id = MediaId::new(28_220_978)?;

        assert_eq!(
            BangumiReviewListParams::new(media_id, BangumiReviewKind::Short).endpoint(),
            REVIEW_SHORT_LIST_ENDPOINT
        );
        assert_eq!(
            BangumiReviewListParams::new(media_id, BangumiReviewKind::Long).endpoint(),
            REVIEW_LONG_LIST_ENDPOINT
        );
        Ok(())
    }

    #[test]
    fn review_params_include_cursor_when_paging() -> BpiResult<()> {
        let params =
            BangumiReviewListParams::new(MediaId::new(28_220_978)?, BangumiReviewKind::Short)
                .sort_by_time(true)
                .cursor("abc");

        let pairs = params.query_pairs();
        assert!(pairs.contains(&("sort", "1".to_string())));
        assert!(pairs.contains(&("cursor", "abc".to_string())));
        Ok(())
    }

    #[test]
    fn user_status_envelope_decodes_follow_flags() -> BpiResult<()> {
        let payload = ApiEnvelope::<BangumiUserStatus>::from_slice(
            br#"{"code":0,"message":"0","result":{"follow":1,"follow_status":2,"pay":0,"vip_info":{},"progress":{}}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.follow, 1);
        assert_eq!(payload.follow_status, 2);
        Ok(())
    }

    #[test]
    fn pgc_index_endpoints_match_documented_urls() {
        assert_eq!(
            INDEX_RESULT_ENDPOINT,
            "https://api.bilibili.com/pgc/season/index/result"
        );
        assert_eq!(
            PGC_RANK_ENDPOINT,
            "https://api.bilibili.com/pgc/web/rank/list"
        );
        assert_eq!(
            SEASON_STATUS_ENDPOINT,
            "https://api.bilibili.com/pgc/view/web/season/user/status"
        );
        assert_eq!(
            FOLLOW_STATUS_UPDATE_ENDPOINT,
            "https://api.bilibili.com/pgc/web/follow/status/update"
        );
    }
}
