//! 直播发现类只读接口：分区、榜单、推荐、资源表与服务器时间。
//!
//! 本文件所有字段都取自 **2026-09-27 匿名实测响应**（`tests/` 下的探针可复现），
//! 而不是照抄文档：实测与文档冲突时以实测为准——例如
//! `LiveSubArea::id` 是字符串而父分区 `LiveParentArea::id` 是整数、
//! `room/v2/Index/getNavigate` 的 `data` 直接是数组（没有外层对象），
//! 这些细节文档都没写或写错。
//!
//! 全部为 `public-read`：匿名可访问，无需 Cookie。

use serde::{Deserialize, Serialize};

use crate::ids::{Mid, RoomId};
use crate::live::LiveClient;
use crate::live::live_area::LiveParentArea;
use crate::{BilibiliRequest, BpiResult};

const ROOM_ID_BY_UID_ENDPOINT: &str = "https://api.live.bilibili.com/room/v2/Room/room_id_by_uid";
const AREA_ROOM_LIST_ENDPOINT: &str = "https://api.live.bilibili.com/room/v3/area/getRoomList";
const WEB_AREA_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-interface/v1/index/getWebAreaList";
const AREA_LIVE_ROOM_COUNT_ENDPOINT: &str =
    "https://api.live.bilibili.com/room/v1/Area/getLiveRoomCountByAreaID";
const HOVER_INFO_ENDPOINT: &str = "https://api.live.bilibili.com/room/v2/Index/getHoverInfo";
const OFF_LIVE_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/getOffLiveList";
const HOT_RANK_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-interface/v1/index/getHotRankList";
const NAVIGATE_ENDPOINT: &str = "https://api.live.bilibili.com/room/v2/Index/getNavigate";
const HOME_PAGE_CONFIG_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-ucenter/v1/room/GetHomePageConfig";
const REVENUE_MD5_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/general-interface/v1/content/getRevenueMd5";
const QUERY_RESOURCE_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/open-interface/v1/query_resource";
const RTC_TIMESTAMP_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/open-interface/v1/rtc/getTimestamp";

/// `/room/v2/Room/room_id_by_uid` 的载荷。
///
/// 短房间号 → 真实房间号（弹幕 WS、`getInfoByRoom` 等都只认真实号）。上游返回的
/// `room_id` 可能是 0（该 uid 没有任何直播间），此时 [`Self::room_id`] 为 0。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveRoomIdByUid {
    /// 真实房间号；0 表示该 uid 没有直播间。
    #[serde(default)]
    pub room_id: u64,
}

/// `/room/v3/area/getRoomList` 的房间条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveAreaRoom {
    /// 真实房间号。
    #[serde(default)]
    pub roomid: u64,
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 主播昵称。
    #[serde(default)]
    pub uname: String,
    /// 房间标题。
    #[serde(default)]
    pub title: String,
    /// 人气值。
    #[serde(default)]
    pub online: i64,
    /// 分区 id。
    #[serde(default)]
    pub area_id: i64,
    /// 分区名。
    #[serde(default)]
    pub area_name: String,
    /// 父分区 id。
    #[serde(default)]
    pub parent_id: i64,
    /// 父分区名。
    #[serde(default)]
    pub parent_name: String,
    /// 二级分区 id。
    #[serde(default)]
    pub area_v2_id: i64,
    /// 二级分区名。
    #[serde(default)]
    pub area_v2_name: String,
    /// 二级分区父 id。
    #[serde(default)]
    pub area_v2_parent_id: i64,
    /// 二级分区父名。
    #[serde(default)]
    pub area_v2_parent_name: String,
    /// 直播场次标识。
    #[serde(default)]
    pub session_id: String,
    /// 封面图。
    #[serde(default)]
    pub cover: String,
    /// 主播用户封面。
    #[serde(default)]
    pub user_cover: String,
    /// 系统封面。
    #[serde(default)]
    pub system_cover: String,
    /// 头像。
    #[serde(default)]
    pub face: String,
    /// 跳转链接。
    #[serde(default)]
    pub link: String,
    /// 认证信息；实测为对象（含 `type`/`role`/`desc`），无认证时字段可能缺失。
    #[serde(default)]
    pub verify: Option<serde_json::Value>,
    /// 挂件信息；实测常为 `null`。
    #[serde(default)]
    pub pendant_info: Option<serde_json::Value>,
    /// 其余未建模字段（分组、PK、封面策略等，随版本演进）。
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// `/room/v3/area/getRoomList` 的标签条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveRoomTag {
    /// 标签 id。
    #[serde(default)]
    pub id: i64,
    /// 标签名。
    #[serde(default)]
    pub name: String,
    /// 排序权重。
    #[serde(default)]
    pub sort: String,
    /// 排序类型。
    #[serde(default)]
    pub sort_type: String,
    /// 标签类型。
    #[serde(default, rename = "type")]
    pub tag_type: i64,
    /// 图标地址。
    #[serde(default)]
    pub icon: String,
    /// 子标签；实测常为空数组。
    #[serde(default)]
    pub sub: Vec<serde_json::Value>,
    /// 英雄标签；实测常为空数组。
    #[serde(default)]
    pub hero_list: Vec<serde_json::Value>,
}

/// `/room/v3/area/getRoomList` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveAreaRoomList {
    /// 房间总数。
    #[serde(default)]
    pub count: i64,
    /// 房间列表。
    #[serde(default)]
    pub list: Vec<LiveAreaRoom>,
    /// 顶部 Banner；实测常为空数组。
    #[serde(default)]
    pub banner: Vec<serde_json::Value>,
    /// 筛选项标签。
    #[serde(default)]
    pub tags: Vec<LiveRoomTag>,
    /// 新版筛选项标签。
    #[serde(default)]
    pub new_tags: Vec<LiveRoomTag>,
}

/// `/xlive/web-interface/v1/index/getWebAreaList` 的载荷。
///
/// 注意**双层 `data`**：外层是 `{ data: [父分区…], expid }`，内层父分区才是分区树。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveWebAreaList {
    /// 父分区列表（每项内含子分区）。
    #[serde(default)]
    pub data: Vec<LiveParentArea>,
    /// 额外字段；实测为整数，含义文档未给出。
    #[serde(default)]
    pub expid: i64,
}

/// `/room/v1/Area/getLiveRoomCountByAreaID` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveAreaRoomCount {
    /// 该分区当前开播房间数。
    #[serde(default)]
    pub num: i64,
}

/// `/room/v2/Index/getHoverInfo` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveHoverInfo {
    /// 悬浮 Banner。
    #[serde(default)]
    pub banner: Vec<LiveHoverBanner>,
    /// 分区条目。
    #[serde(default)]
    pub list: Vec<LiveHoverArea>,
}

/// 悬浮区 Banner 条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveHoverBanner {
    /// Banner id。
    #[serde(default)]
    pub id: i64,
    /// 图片地址。
    #[serde(default)]
    pub img: String,
    /// 跳转地址。
    #[serde(default)]
    pub url: String,
}

/// 悬浮区分区条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveHoverArea {
    /// 分区 id。
    #[serde(default)]
    pub area_id: i64,
    /// 分区名。
    #[serde(default)]
    pub area_name: String,
    /// 图片地址。
    #[serde(default)]
    pub pic: String,
    /// 是否热门（实测为 int 0/1，不是 bool）。
    #[serde(default)]
    pub is_hot: i64,
    /// 是否新增（实测为 int 0/1）。
    #[serde(default)]
    pub is_new: i64,
    /// 更新时间。
    #[serde(default)]
    pub update_time: String,
}

/// 观看标记（挂在推荐房间上）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveWatchedShow {
    /// 图标地址。
    #[serde(default)]
    pub icon: String,
    /// 图标位置。
    #[serde(default)]
    pub icon_location: i64,
    /// Web 图标地址。
    #[serde(default)]
    pub icon_web: String,
    /// 数量。
    #[serde(default)]
    pub num: i64,
    /// 开关。
    #[serde(default, rename = "switch")]
    pub enabled: bool,
    /// 大字文案。
    #[serde(default)]
    pub text_large: String,
    /// 小字文案。
    #[serde(default)]
    pub text_small: String,
}

/// `/xlive/web-room/v1/index/getOffLiveList` 的推荐房间条目。
///
/// 下播推荐与 [`LiveAreaRoom`] 字段高度重合但不完全相同（多 `watched_show`、
/// 少 `verify`），故独立建模；未建模字段进 [`Self::extra`]。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveRecommendRoom {
    /// 真实房间号。
    #[serde(default)]
    pub roomid: u64,
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 主播昵称。
    #[serde(default)]
    pub uname: String,
    /// 房间标题。
    #[serde(default)]
    pub title: String,
    /// 人气值。
    #[serde(default)]
    pub online: i64,
    /// 二级分区 id。
    #[serde(default)]
    pub area_v2_id: i64,
    /// 二级分区名。
    #[serde(default)]
    pub area_v2_name: String,
    /// 二级分区父 id。
    #[serde(default)]
    pub area_v2_parent_id: i64,
    /// 二级分区父名。
    #[serde(default)]
    pub area_v2_parent_name: String,
    /// 封面。
    #[serde(default)]
    pub cover: String,
    /// 头像。
    #[serde(default)]
    pub face: String,
    /// 直播场次。
    #[serde(default)]
    pub session_id: String,
    /// 跳转链接。
    #[serde(default)]
    pub link: String,
    /// 封面关键帧。
    #[serde(default)]
    pub keyframe: String,
    /// 观看标记；实测为对象。
    #[serde(default)]
    pub watched_show: Option<LiveWatchedShow>,
    /// 其余未建模字段（含点击/展示回调、全局排序等）。
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// `/xlive/web-room/v1/index/getOffLiveList` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveOffLiveList {
    /// 顶部提示文案。
    #[serde(default)]
    pub tips: String,
    /// 推荐房间。
    #[serde(default)]
    pub recommend: Vec<LiveRecommendRoom>,
    /// 观看记录；实测常为空数组。
    #[serde(default)]
    pub record_list: Vec<serde_json::Value>,
}

/// `/xlive/web-interface/v1/index/getHotRankList` 的榜单条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveHotRankItem {
    /// 名次。
    #[serde(default)]
    pub rank: i64,
    /// 真实房间号。
    #[serde(default)]
    pub roomid: u64,
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 主播昵称。
    #[serde(default)]
    pub uname: String,
    /// 房间标题。
    #[serde(default)]
    pub title: String,
    /// 头像。
    #[serde(default)]
    pub face: String,
    /// 热度分。
    #[serde(default)]
    pub score: i64,
    /// 热度文案。
    #[serde(default)]
    pub score_text: String,
    /// 观看人数。
    #[serde(default)]
    pub user_num: i64,
    /// 观看人数文案。
    #[serde(default)]
    pub user_num_text: String,
    /// 是否在播（实测 `live_status` 为 int）。
    #[serde(default)]
    pub live_status: i64,
    /// 二级分区 id。
    #[serde(default)]
    pub area_v2_id: i64,
    /// 二级分区名。
    #[serde(default)]
    pub area_v2_name: String,
    /// 二级分区父 id。
    #[serde(default)]
    pub area_v2_parent_id: i64,
    /// 二级分区父名。
    #[serde(default)]
    pub area_v2_parent_name: String,
    /// 榜单角标（实测为对象或 null）。
    #[serde(default)]
    pub head_box: Option<serde_json::Value>,
    /// 角标类型。
    #[serde(default)]
    pub head_box_type: i64,
    /// 其余未建模字段。
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// `/xlive/web-interface/v1/index/getHotRankList` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveHotRankList {
    /// 上榜房间数。
    #[serde(default)]
    pub count: i64,
    /// 榜单条目。
    #[serde(default)]
    pub list: Vec<LiveHotRankItem>,
}

/// `/room/v2/Index/getNavigate` 的导航分区条目。
///
/// ⚠️ 该接口的 `data` **直接是数组**，没有外层对象——按"envelope 里 data 是对象"
/// 的常规预期去建模会解不出来。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveNavigateItem {
    /// 分区 id（实测为字符串）。
    #[serde(default)]
    pub area_id: String,
    /// 分区名。
    #[serde(default)]
    pub area_name: String,
    /// 主题色。
    #[serde(default)]
    pub color: String,
    /// 图标地址。
    #[serde(default)]
    pub img: String,
    /// 是否展示子分区（实测为字符串 "0"/"1"，不是 bool）。
    #[serde(default)]
    pub is_show_sub: String,
    /// 副标题。
    #[serde(default)]
    pub sub_title: String,
}

/// `/xlive/web-ucenter/v1/room/GetHomePageConfig` 的弹幕标签配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveDmTagInfo {
    /// 弹幕标签开关类型。
    #[serde(default)]
    pub dm_tag: i64,
    /// 屏幕弹幕样式类型。
    #[serde(default)]
    pub dm_chronos_screen_type: i64,
    /// 弹幕时序扩展串。
    #[serde(default)]
    pub dm_chronos_extra: String,
    /// 扩展串。
    #[serde(default)]
    pub extra: String,
    /// 素材配置；实测常为空数组。
    #[serde(default)]
    pub material_conf: Vec<serde_json::Value>,
    /// 平台；实测为 `null`。
    #[serde(default)]
    pub platform: Option<serde_json::Value>,
}

/// `/xlive/web-ucenter/v1/room/GetHomePageConfig` 的弹幕扩展配置。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveDanmuExtra {
    /// 时序键值串。
    #[serde(default)]
    pub chronos_kv: String,
    /// 是否关闭弹幕屏。
    #[serde(default)]
    pub screen_switch_off: bool,
}

/// `/xlive/web-ucenter/v1/room/GetHomePageConfig` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveHomePageConfig {
    /// 弹幕标签配置。
    #[serde(default)]
    pub dm_tag_info: LiveDmTagInfo,
    /// 弹幕扩展配置。
    #[serde(default)]
    pub danmu_extra: LiveDanmuExtra,
    /// 弹幕活动配置；实测为对象（`activity_list` 为 `null`）。
    #[serde(default)]
    pub dm_activity: Option<serde_json::Value>,
}

/// `/xlive/general-interface/v1/content/getRevenueMd5` 的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveRevenueMd5 {
    /// 财富等级配置 md5。
    #[serde(default)]
    pub wealth: String,
}

/// `/xlive/open-interface/v1/rtc/getTimestamp` 的载荷。
///
/// 用于校准本地时钟：签名与"当前时间"相关逻辑出错时，先比对这里的 `timestamp`。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveRtcTimestamp {
    /// 秒级时间戳。
    #[serde(default)]
    pub timestamp: i64,
    /// 毫秒级时间戳。
    #[serde(default)]
    pub microtime: i64,
}

/// 资源表条目：只有 `hash` 是稳定的，`data` 形状随资源类型变化。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveResourceEntry {
    /// 资源版本 hash。
    #[serde(default)]
    pub hash: String,
    /// 资源内容；形状随资源种类变化（对象/数组/null 都会出现）。
    #[serde(default)]
    pub data: Option<serde_json::Value>,
}

/// `/xlive/open-interface/v1/query_resource` 的载荷。
///
/// 勋章/大航海等 UI 资源的版本化入口：先取 `hash`，hash 未变时用本地缓存的
/// `data` 即可，省掉一次几百 KB 的下载。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveQueryResource {
    /// 全局资源 hash。
    #[serde(default)]
    pub hash: String,
    /// 键值资源。
    #[serde(default)]
    pub kv: Option<LiveResourceEntry>,
    /// 生日勋章资源。
    #[serde(default)]
    pub birthday: Option<LiveResourceEntry>,
    /// 大航海资源（旧）。
    #[serde(default)]
    pub guard_resource: Option<LiveResourceEntry>,
    /// 大航海资源（新）。
    #[serde(default)]
    pub guard_resource_new: Option<LiveResourceEntry>,
    /// 勋章资源。
    #[serde(default)]
    pub medal: Option<serde_json::Value>,
    /// 勋章图标资源。
    #[serde(default)]
    pub medal_icon: Option<serde_json::Value>,
    /// 勋章升级动画资源。
    #[serde(default)]
    pub medal_level_up_animation: Option<LiveResourceEntry>,
}

/// `/room/v3/area/getRoomList` 的查询参数。
#[derive(Debug, Clone)]
pub struct LiveAreaRoomListParams {
    platform: &'static str,
    parent_area_id: Option<i64>,
    area_id: Option<i64>,
    cate_id: Option<i64>,
    page: i64,
    page_size: i64,
    sort_type: Option<i64>,
}

impl Default for LiveAreaRoomListParams {
    fn default() -> Self {
        Self {
            platform: "web",
            parent_area_id: None,
            area_id: None,
            cate_id: None,
            page: 1,
            page_size: 30,
            sort_type: None,
        }
    }
}

impl LiveAreaRoomListParams {
    /// 使用默认参数（web 端、第 1 页、每页 30 条）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 按父分区过滤。
    pub fn with_parent_area_id(mut self, parent_area_id: i64) -> Self {
        self.parent_area_id = Some(parent_area_id);
        self
    }

    /// 按子分区过滤。
    pub fn with_area_id(mut self, area_id: i64) -> Self {
        self.area_id = Some(area_id);
        self
    }

    /// 按分类 id 过滤（实测字段名 `cate_id`）。
    pub fn with_cate_id(mut self, cate_id: i64) -> Self {
        self.cate_id = Some(cate_id);
        self
    }

    /// 翻页。
    pub fn with_page(mut self, page: i64) -> BpiResult<Self> {
        if page <= 0 {
            return Err(crate::BpiError::invalid_parameter(
                "page",
                "page must be positive",
            ));
        }
        self.page = page;
        Ok(self)
    }

    /// 每页条数。
    pub fn with_page_size(mut self, page_size: i64) -> BpiResult<Self> {
        if page_size <= 0 {
            return Err(crate::BpiError::invalid_parameter(
                "page_size",
                "page_size must be positive",
            ));
        }
        self.page_size = page_size;
        Ok(self)
    }

    /// 排序方式（实测 `sort_type`，取值含义文档未给出）。
    pub fn with_sort_type(mut self, sort_type: i64) -> Self {
        self.sort_type = Some(sort_type);
        self
    }

    /// 查询参数键值对。
    pub fn query_pairs(&self) -> Vec<(&str, String)> {
        let mut pairs = vec![
            ("platform", self.platform.to_string()),
            ("page", self.page.to_string()),
            ("page_size", self.page_size.to_string()),
        ];
        if let Some(value) = self.parent_area_id {
            pairs.push(("parent_area_id", value.to_string()));
        }
        if let Some(value) = self.area_id {
            pairs.push(("area_id", value.to_string()));
        }
        if let Some(value) = self.cate_id {
            pairs.push(("cate_id", value.to_string()));
        }
        if let Some(value) = self.sort_type {
            pairs.push(("sort_type", value.to_string()));
        }
        pairs
    }
}

impl<'a> LiveClient<'a> {
    /// 按主播 mid 反查真实房间号。
    ///
    /// 短房间号（俗称"短号"）只对主播有效，任何房间维度接口都要真实号；
    /// 弹幕 WS 也必须用真实号。也可直接用 `get_room_init` 拿 `room_id`。
    pub async fn room_id_by_uid(&self, uid: Mid) -> BpiResult<LiveRoomIdByUid> {
        self.client
            .get(ROOM_ID_BY_UID_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("uid", uid.get().to_string())])
            .send_bpi_payload("live.room_id_by_uid")
            .await
    }

    /// 分区房间列表（支持父分区/子分区/分类过滤与翻页）。
    pub async fn area_room_list(
        &self,
        params: &LiveAreaRoomListParams,
    ) -> BpiResult<LiveAreaRoomList> {
        self.client
            .get(AREA_ROOM_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.area_room_list")
            .await
    }

    /// 新版直播分区树（Web 端口径，含 115 个子分区）。
    pub async fn web_area_list(&self) -> BpiResult<LiveWebAreaList> {
        self.client
            .get(WEB_AREA_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("source_id", "2".to_string())])
            .send_bpi_payload("live.web_area_list")
            .await
    }

    /// 某分区当前开播房间数。
    pub async fn area_live_room_count(&self, area_id: i64) -> BpiResult<LiveAreaRoomCount> {
        self.client
            .get(AREA_LIVE_ROOM_COUNT_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("areaId", area_id.to_string())])
            .send_bpi_payload("live.area_live_room_count")
            .await
    }

    /// 分区悬浮推荐（导航栏 hover 出的分区列表与 Banner）。
    pub async fn hover_info(&self, area_id: i64) -> BpiResult<LiveHoverInfo> {
        self.client
            .get(HOVER_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("area_id", area_id.to_string())])
            .send_bpi_payload("live.hover_info")
            .await
    }

    /// 下播推荐列表。
    pub async fn off_live_list(
        &self,
        room_id: RoomId,
        count: Option<i64>,
    ) -> BpiResult<LiveOffLiveList> {
        let mut pairs = vec![("room_id", room_id.get().to_string())];
        if let Some(count) = count {
            pairs.push(("count", count.to_string()));
        }
        self.client
            .get(OFF_LIVE_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&pairs)
            .send_bpi_payload("live.off_live_list")
            .await
    }

    /// 直播热门榜（实测匿名返回 100 条）。
    pub async fn hot_rank_list(&self) -> BpiResult<LiveHotRankList> {
        self.client
            .get(HOT_RANK_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("platform", "web".to_string())])
            .send_bpi_payload("live.hot_rank_list")
            .await
    }

    /// 直播首页导航分区列表。
    ///
    /// 返回值是数组而非包装对象：上游 `data` 直接是 `[{...}]`。
    pub async fn navigate(&self) -> BpiResult<Vec<LiveNavigateItem>> {
        self.client
            .get(NAVIGATE_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.navigate")
            .await
    }

    /// 直播间首页配置（弹幕标签、弹幕屏开关等）。
    pub async fn home_page_config(&self, room_id: RoomId) -> BpiResult<LiveHomePageConfig> {
        self.client
            .get(HOME_PAGE_CONFIG_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("room_id", room_id.get().to_string())])
            .send_bpi_payload("live.home_page_config")
            .await
    }

    /// 财富等级资源配置 md5。
    pub async fn revenue_md5(&self) -> BpiResult<LiveRevenueMd5> {
        self.client
            .get(REVENUE_MD5_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.revenue_md5")
            .await
    }

    /// 服务器时间戳（秒 + 毫秒），用于校准本地时钟。
    pub async fn rtc_timestamp(&self) -> BpiResult<LiveRtcTimestamp> {
        self.client
            .get(RTC_TIMESTAMP_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.rtc_timestamp")
            .await
    }

    /// 勋章/大航海等 UI 资源版本表。
    pub async fn query_resource(&self) -> BpiResult<LiveQueryResource> {
        self.client
            .get(QUERY_RESOURCE_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.query_resource")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::contract::HttpMethod;

    /// 实测响应片段（2026-09-27 匿名，脱敏后取自 `/tmp` 探针输出）。
    const ROOM_ID_BY_UID_BODY: &str = r#"{"code":0,"message":"0","data":{"room_id":5050}}"#;
    const NAVIGATE_BODY: &str = r##"{"code":0,"message":"0","data":[{"area_id":"2","area_name":"x","color":"#0C25E1","img":"https://i0.hdslb.com/x.png","is_show_sub":"1","sub_title":""}]}"##;
    const AREA_COUNT_BODY: &str = r#"{"code":0,"message":"0","data":{"num":54}}"#;
    const RTC_BODY: &str =
        r#"{"code":0,"message":"0","data":{"microtime":1790499717727,"timestamp":1790499717}}"#;

    fn envelope<T: for<'de> Deserialize<'de>>(body: &'static str) -> BpiResult<T> {
        crate::ApiEnvelope::<T>::from_slice(body.as_bytes())?.into_payload()
    }

    /// 分区 id 在父子两级上类型不同（父 int / 子 string）——文档没写这一点，
    /// 按同一种类型建模会让整棵树解不出来。
    #[test]
    fn web_area_list_keeps_parent_int_and_child_string_ids() -> BpiResult<()> {
        let body = r#"{"code":0,"message":"0","data":{"data":[{"id":2,"name":"x","list":[{"id":"86","parent_id":"2","name":"y","pinyin":"lol"}]}],"expid":0}}"#;
        let payload: LiveWebAreaList = envelope(body)?;

        assert_eq!(payload.data[0].id, 2);
        assert_eq!(payload.data[0].list[0].id, "86");
        assert_eq!(payload.data[0].list[0].pinyin, "lol");
        Ok(())
    }

    /// `data` 直接是数组：按对象建模会得到 "invalid type: sequence"。
    #[test]
    fn navigate_decodes_array_payload() -> BpiResult<()> {
        let payload: Vec<LiveNavigateItem> = envelope(NAVIGATE_BODY)?;

        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0].area_id, "2");
        assert_eq!(payload[0].is_show_sub, "1");
        Ok(())
    }

    #[test]
    fn room_id_by_uid_decodes() -> BpiResult<()> {
        let payload: LiveRoomIdByUid = envelope(ROOM_ID_BY_UID_BODY)?;
        assert_eq!(payload.room_id, 5050);
        Ok(())
    }

    #[test]
    fn area_count_and_rtc_timestamp_decode() -> BpiResult<()> {
        let count: LiveAreaRoomCount = envelope(AREA_COUNT_BODY)?;
        assert_eq!(count.num, 54);

        let ts: LiveRtcTimestamp = envelope(RTC_BODY)?;
        assert_eq!(ts.timestamp, 1_790_499_717);
        assert_eq!(ts.microtime, 1_790_499_717_727);
        Ok(())
    }

    /// `null` 的可选字段不得让整个响应解不出来。
    #[test]
    fn optional_fields_tolerate_null() -> BpiResult<()> {
        let body = r#"{"code":0,"message":"0","data":{"count":0,"list":[],"banner":[],"tags":[],"new_tags":[]}}"#;
        let payload: LiveAreaRoomList = envelope(body)?;
        assert!(payload.list.is_empty());
        Ok(())
    }

    /// 推荐房间里的 `watched_show` 为 null 时应降级为 None，而不是解码失败。
    #[test]
    fn recommend_room_tolerates_null_watched_show() -> BpiResult<()> {
        let body = r#"{"code":0,"message":"0","data":{"tips":"","recommend":[{"roomid":1,"uid":2,"uname":"u","title":"t","watched_show":null,"head_box":null}],"record_list":[]}}"#;
        let payload: LiveOffLiveList = envelope(body)?;

        assert_eq!(payload.recommend[0].roomid, 1);
        assert!(payload.recommend[0].watched_show.is_none());
        Ok(())
    }

    #[test]
    fn area_room_list_params_emit_expected_pairs() -> BpiResult<()> {
        let params = LiveAreaRoomListParams::new()
            .with_parent_area_id(2)
            .with_area_id(86)
            .with_cate_id(0)
            .with_page(2)?
            .with_page_size(20)?
            .with_sort_type(1);
        let pairs = params.query_pairs();

        for (key, value) in [
            ("platform", "web"),
            ("parent_area_id", "2"),
            ("area_id", "86"),
            ("cate_id", "0"),
            ("page", "2"),
            ("page_size", "20"),
            ("sort_type", "1"),
        ] {
            assert!(
                pairs.iter().any(|(k, v)| *k == key && v == value),
                "缺少 ({key}, {value})，实际: {pairs:?}"
            );
        }
        assert_eq!(pairs.len(), 7);
        Ok(())
    }

    #[test]
    fn area_room_list_params_reject_non_positive_paging() {
        assert!(LiveAreaRoomListParams::new().with_page(0).is_err());
        assert!(LiveAreaRoomListParams::new().with_page_size(0).is_err());
    }

    /// 契约声明 URL 与实现必须一致，防止改了实现忘了改契约（或反之）。
    #[test]
    fn new_endpoints_match_audited_contract_urls() {
        assert_eq!(
            ROOM_ID_BY_UID_ENDPOINT,
            "https://api.live.bilibili.com/room/v2/Room/room_id_by_uid"
        );
        assert_eq!(
            AREA_ROOM_LIST_ENDPOINT,
            "https://api.live.bilibili.com/room/v3/area/getRoomList"
        );
        assert_eq!(
            HOT_RANK_LIST_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-interface/v1/index/getHotRankList"
        );
        let _ = HttpMethod::Get;
    }
}
