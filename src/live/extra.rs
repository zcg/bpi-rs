//! 直播间信息、礼物、粉丝牌、榜单与关注主播接口
//!
//! 参考 [lifeich1/bilibili-api-rs](https://github.com/lifeich1/bilibili-api-rs)
//! 的 `api_info/live.json` 接口定义。

use serde::{Deserialize, Serialize};

use crate::ids::{Mid, RoomId};
use crate::live::LiveClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const ROOM_INFO_BY_ID_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/getInfoByRoom";
const USER_INFO_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-ucenter/user/get_user_info";
const GIFT_BAG_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/gift/bag_list";
const FANS_MEDAL_PANEL_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-ucenter/v1/fansMedal/panel";
const LIVE_INFO_ENDPOINT: &str = "https://api.live.bilibili.com/xlive/web-ucenter/user/live_info";
const HALF_INITIAL_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/fuxi-interface/general/half/initial";
const POPULAR_TICKET_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/general-interface/v1/rank/getUserPopularTicketsNum";
const TAB_ROOM_GIFT_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/giftPanel/tabRoomGiftList";
const GIFT_CONFIG_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/giftPanel/giftConfig";
const LIVE_ANCHOR_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v1/relation/liveAnchor";
const UNLIVE_ANCHOR_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v1/relation/unliveAnchor";
const MEDAL_RANK_ENDPOINT: &str = "https://api.live.bilibili.com/rankdb/v1/RoomRank/webMedalRank";
const SEVEN_RANK_ENDPOINT: &str = "https://api.live.bilibili.com/rankdb/v1/RoomRank/webSevenRank";
const ONLINE_GOLD_RANK_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/general-interface/v1/rank/getOnlineGoldRank";
const USER_GUARDS_ENDPOINT: &str = "https://api.live.bilibili.com/xlive/web-ucenter/user/guards";

/// 礼物包裹条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveGiftBagItem {
    /// 包裹 id。
    ///
    /// 送背包礼物时（`xlive/revenue/v2/gift/sendBag`）这是**必填参数**，此前模型
    /// 丢弃了它，等于"拿到了背包却送不出去"——调用方只能自己再发一次原始请求。
    #[serde(default)]
    pub bag_id: u64,
    /// 礼物 id。
    #[serde(default)]
    pub gift_id: u64,
    /// 礼物数量。
    #[serde(default)]
    pub gift_num: u64,
    /// 礼物名称。
    #[serde(default)]
    pub gift_name: String,
    /// 礼物封面。
    #[serde(default)]
    pub gift_icon: String,
    /// 过期时间。
    #[serde(default)]
    pub expire_at: i64,
}

/// `/xlive/web-room/v1/gift/bag_list` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveGiftBagList {
    /// 礼物包裹列表。
    #[serde(default)]
    pub list: Vec<LiveGiftBagItem>,
    /// 礼物总数量。
    #[serde(default)]
    pub count: u64,
    /// 服务端时间（秒）；实测存在。
    #[serde(default)]
    pub time: i64,
    /// 礼物配置；实测存在但常为 `null`。
    #[serde(default)]
    pub gift_config: Option<serde_json::Value>,
}

/// 粉丝牌面板参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveFansMedalPanelParams {
    room_id: Option<u64>,
    target_id: Option<u64>,
    page: u32,
    page_size: u32,
}

impl Default for LiveFansMedalPanelParams {
    fn default() -> Self {
        Self {
            room_id: None,
            target_id: None,
            page: 1,
            page_size: 10,
        }
    }
}

impl LiveFansMedalPanelParams {
    /// 创建粉丝牌面板参数（默认第 1 页、每页 10 条）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 按房间号过滤。
    pub fn room_id(mut self, room_id: u64) -> Self {
        self.room_id = Some(room_id);
        self
    }

    /// 按主播 mid 过滤。
    pub fn target_id(mut self, target_id: u64) -> Self {
        self.target_id = Some(target_id);
        self
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码为 0 或每页条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("page", "page must be positive"));
        }
        if page_size == 0 {
            return Err(BpiError::invalid_parameter(
                "pageSize",
                "page size must be positive",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("pageSize", self.page_size.to_string())];
        if let Some(room_id) = self.room_id {
            pairs.push(("roomId", room_id.to_string()));
        }
        if let Some(target_id) = self.target_id {
            pairs.push(("target_id", target_id.to_string()));
        }
        pairs.push(("page", self.page.to_string()));
        pairs
    }
}

/// 房间榜（勋章榜/七日榜）参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveRoomRankParams {
    room_id: RoomId,
    ruid: u64,
}

impl LiveRoomRankParams {
    /// 使用真实房间号与主播 mid 创建参数。
    ///
    /// # Errors
    ///
    /// 主播 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(room_id: RoomId, ruid: u64) -> BpiResult<Self> {
        if ruid == 0 {
            return Err(BpiError::invalid_parameter("ruid", "id must be non-zero"));
        }

        Ok(Self { room_id, ruid })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("roomid", self.room_id.to_string()),
            ("ruid", self.ruid.to_string()),
        ]
    }
}

/// 高能榜（在线金榜）参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveOnlineGoldRankParams {
    room_id: RoomId,
    ruid: u64,
    page: u32,
    page_size: u32,
}

impl LiveOnlineGoldRankParams {
    /// 使用真实房间号与主播 mid 创建参数。
    ///
    /// # Errors
    ///
    /// 主播 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(room_id: RoomId, ruid: u64) -> BpiResult<Self> {
        if ruid == 0 {
            return Err(BpiError::invalid_parameter("ruid", "id must be non-zero"));
        }

        Ok(Self {
            room_id,
            ruid,
            page: 1,
            page_size: 30,
        })
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码或每页条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("page", "page must be positive"));
        }
        if page_size == 0 {
            return Err(BpiError::invalid_parameter(
                "page_size",
                "page size must be positive",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("room_id", self.room_id.to_string()),
            ("ruid", self.ruid.to_string()),
            ("page", self.page.to_string()),
            ("page_size", self.page_size.to_string()),
        ]
    }
}

/// 房间特殊礼物列表参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveTabRoomGiftParams {
    room_id: RoomId,
    tab_id: u32,
    area_id: Option<u64>,
    area_parent_id: Option<u64>,
}

impl LiveTabRoomGiftParams {
    /// 使用房间号与礼物 tab 编号创建参数（2 特权礼物、3 定制礼物）。
    pub fn new(room_id: RoomId, tab_id: u32) -> Self {
        Self {
            room_id,
            tab_id,
            area_id: None,
            area_parent_id: None,
        }
    }

    /// 指定分区。
    pub fn areas(mut self, area_id: u64, area_parent_id: u64) -> Self {
        self.area_id = Some(area_id);
        self.area_parent_id = Some(area_parent_id);
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("room_id", self.room_id.to_string()),
            ("platform", "pc".to_string()),
            ("source", "live".to_string()),
            ("tab_id", self.tab_id.to_string()),
            ("build", "1".to_string()),
        ];
        if let Some(area_id) = self.area_id {
            pairs.push(("area_id", area_id.to_string()));
        }
        if let Some(area_parent_id) = self.area_parent_id {
            pairs.push(("area_parent_id", area_parent_id.to_string()));
        }
        pairs
    }
}

/// 礼物配置参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LiveGiftConfigParams {
    room_id: Option<RoomId>,
    area_id: Option<u64>,
    area_parent_id: Option<u64>,
}

impl LiveGiftConfigParams {
    /// 创建礼物配置参数（房间号与分区均可选）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 指定房间号。
    pub fn room_id(mut self, room_id: RoomId) -> Self {
        self.room_id = Some(room_id);
        self
    }

    /// 指定分区。
    pub fn areas(mut self, area_id: u64, area_parent_id: u64) -> Self {
        self.area_id = Some(area_id);
        self.area_parent_id = Some(area_parent_id);
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("platform", "pc".to_string()),
            ("source", "live".to_string()),
        ];
        if let Some(room_id) = self.room_id {
            pairs.push(("room_id", room_id.to_string()));
        }
        if let Some(area_id) = self.area_id {
            pairs.push(("area_id", area_id.to_string()));
        }
        if let Some(area_parent_id) = self.area_parent_id {
            pairs.push(("area_parent_id", area_parent_id.to_string()));
        }
        pairs
    }
}

/// 关注主播分页参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveFollowedAnchorParams {
    page: u32,
    page_size: u32,
}

impl Default for LiveFollowedAnchorParams {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 30,
        }
    }
}

impl LiveFollowedAnchorParams {
    /// 创建默认分页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码或每页条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("page", "page must be positive"));
        }
        if page_size == 0 {
            return Err(BpiError::invalid_parameter(
                "page_size",
                "page size must be positive",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }
}

/// 自己开通的大航海分页参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveUserGuardsParams {
    page: u32,
    page_size: u32,
}

impl Default for LiveUserGuardsParams {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 10,
        }
    }
}

impl LiveUserGuardsParams {
    /// 创建默认分页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码或每页条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("page", "page must be positive"));
        }
        if page_size == 0 {
            return Err(BpiError::invalid_parameter(
                "page_size",
                "page size must be positive",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("page", self.page.to_string()),
            ("page_size", self.page_size.to_string()),
        ]
    }
}

/// 自己在大航海计划中的信息参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveHalfInitialParams {
    room_id: RoomId,
    uid: Mid,
}

impl LiveHalfInitialParams {
    /// 使用真实房间号与主播 mid 创建参数。
    pub fn new(room_id: RoomId, uid: Mid) -> Self {
        Self { room_id, uid }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("actId", "100061".to_string()),
            ("roomId", self.room_id.to_string()),
            ("uid", self.uid.to_string()),
            ("csrf", csrf.to_string()),
            ("csrf_token", csrf.to_string()),
        ]
    }
}

impl<'a> LiveClient<'a> {
    /// 获取直播间信息（标题、简介等）。
    ///
    /// ⚠️ 该接口**必须**带 WBI 签名：不加 `wts`/`w_rid` 实测直接返回 `-352`
    /// 风控拒绝（同模块的 `danmu_info` 早就是签名的，这里此前是遗漏）。
    pub async fn get_info_by_room(&self, room_id: RoomId) -> BpiResult<serde_json::Value> {
        let query = self
            .client
            .get_wbi_sign2(vec![("room_id", room_id.to_string())])
            .await?;

        self.client
            .get(ROOM_INFO_BY_ID_ENDPOINT)
            .with_bilibili_headers()
            .query(&query)
            .send_bpi_payload("live.get_info_by_room")
            .await
    }

    /// 获取当前账号的直播用户等级等信息。
    pub async fn user_info(&self) -> BpiResult<serde_json::Value> {
        self.client
            .get(USER_INFO_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.user_info")
            .await
    }

    /// 获取当前账号的礼物包裹。
    ///
    /// `room_id` 是上游推荐的查询维度：不同直播间的可赠送礼物不同。传 `None` 时
    /// 保持旧行为（不带该参数）。
    pub async fn gift_bag_list(&self, room_id: Option<RoomId>) -> BpiResult<LiveGiftBagList> {
        let mut pairs = Vec::new();
        if let Some(room_id) = room_id {
            pairs.push(("room_id", room_id.get().to_string()));
        }
        self.client
            .get(GIFT_BAG_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&pairs)
            .send_bpi_payload("live.gift_bag_list")
            .await
    }

    /// 获取粉丝牌面板。
    pub async fn fans_medal_panel(
        &self,
        params: LiveFansMedalPanelParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(FANS_MEDAL_PANEL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.fans_medal_panel")
            .await
    }

    /// 获取当前账号的粉丝牌、粉丝勋章、大航海等数据。
    pub async fn live_info(&self) -> BpiResult<serde_json::Value> {
        self.client
            .get(LIVE_INFO_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.live_info")
            .await
    }

    /// 获取当前账号在某房间的大航海信息（等级、经验等）。
    pub async fn half_initial(
        &self,
        params: LiveHalfInitialParams,
    ) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;

        self.client
            .post(HALF_INITIAL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("live.half_initial")
            .await
    }

    /// 获取当前账号在直播间的剩余人气票数量。
    pub async fn popular_ticket(&self, ruid: u64) -> BpiResult<serde_json::Value> {
        if ruid == 0 {
            return Err(BpiError::invalid_parameter("ruid", "id must be non-zero"));
        }

        self.client
            .get(POPULAR_TICKET_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("ruid", ruid.to_string()), ("source", "live".to_string())])
            .send_bpi_payload("live.popular_ticket")
            .await
    }

    /// 获取房间的特殊礼物列表（特权/定制）。
    pub async fn tab_room_gift_list(
        &self,
        params: LiveTabRoomGiftParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(TAB_ROOM_GIFT_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.tab_room_gift_list")
            .await
    }

    /// 获取全部礼物配置信息。
    pub async fn gift_config(&self, params: LiveGiftConfigParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(GIFT_CONFIG_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.gift_config")
            .await
    }

    /// 获取关注列表中正在直播的主播信息。
    pub async fn live_anchor(&self) -> BpiResult<serde_json::Value> {
        self.client
            .get(LIVE_ANCHOR_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("filterRule", "0"), ("need_recommend", "1")])
            .send_bpi_payload("live.live_anchor")
            .await
    }

    /// 获取关注列表中未在直播的主播信息。
    pub async fn unlive_anchor(
        &self,
        params: LiveFollowedAnchorParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(UNLIVE_ANCHOR_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("page", params.page.to_string()),
                ("pagesize", params.page_size.to_string()),
            ])
            .send_bpi_payload("live.unlive_anchor")
            .await
    }

    /// 获取粉丝勋章排行榜。
    pub async fn medal_rank(&self, params: LiveRoomRankParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(MEDAL_RANK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.medal_rank")
            .await
    }

    /// 获取直播间七日榜。
    pub async fn seven_rank(&self, params: LiveRoomRankParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(SEVEN_RANK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.seven_rank")
            .await
    }

    /// 获取直播间高能榜（在线金榜）。
    pub async fn online_gold_rank(
        &self,
        params: LiveOnlineGoldRankParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(ONLINE_GOLD_RANK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.online_gold_rank")
            .await
    }

    /// 获取当前账号开通的大航海列表。
    pub async fn user_guards(&self, params: LiveUserGuardsParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(USER_GUARDS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.user_guards")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room_id() -> BpiResult<RoomId> {
        RoomId::new(1_016_818)
    }

    fn mid() -> BpiResult<Mid> {
        Mid::new(2)
    }

    #[test]
    fn fans_medal_panel_params_include_page_size() -> BpiResult<()> {
        let pairs = LiveFansMedalPanelParams::new()
            .room_id(1_016_818)
            .target_id(2)
            .query_pairs();

        assert!(pairs.contains(&("pageSize", "10".to_string())));
        assert!(pairs.contains(&("roomId", "1016818".to_string())));
        assert!(pairs.contains(&("target_id", "2".to_string())));
        Ok(())
    }

    #[test]
    fn fans_medal_panel_params_reject_zero_page_size() {
        assert!(LiveFansMedalPanelParams::new().page(1, 0).is_err());
    }

    #[test]
    fn room_rank_params_reject_zero_ruid() -> BpiResult<()> {
        assert!(LiveRoomRankParams::new(room_id()?, 0).is_err());
        Ok(())
    }

    #[test]
    fn tab_gift_params_include_pc_defaults() -> BpiResult<()> {
        let pairs = LiveTabRoomGiftParams::new(room_id()?, 2).query_pairs();

        assert!(pairs.contains(&("platform", "pc".to_string())));
        assert!(pairs.contains(&("tab_id", "2".to_string())));
        assert!(pairs.contains(&("build", "1".to_string())));
        Ok(())
    }

    #[test]
    fn gift_config_params_allow_empty() {
        let pairs = LiveGiftConfigParams::new().query_pairs();

        assert!(pairs.contains(&("source", "live".to_string())));
        assert!(!pairs.iter().any(|(key, _)| *key == "room_id"));
    }

    #[test]
    fn half_initial_params_duplicate_csrf() -> BpiResult<()> {
        let params = LiveHalfInitialParams::new(room_id()?, mid()?);
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("actId", "100061".to_string())));
        assert!(form.contains(&("csrf", "csrf-token".to_string())));
        assert!(form.contains(&("csrf_token", "csrf-token".to_string())));
        Ok(())
    }

    #[test]
    fn live_extra_endpoints_match_reference() {
        assert_eq!(
            GIFT_BAG_LIST_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v1/gift/bag_list"
        );
        assert_eq!(
            FANS_MEDAL_PANEL_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-ucenter/v1/fansMedal/panel"
        );
        assert_eq!(
            MEDAL_RANK_ENDPOINT,
            "https://api.live.bilibili.com/rankdb/v1/RoomRank/webMedalRank"
        );
        assert_eq!(
            LIVE_ANCHOR_ENDPOINT,
            "https://api.live.bilibili.com/xlive/app-interface/v1/relation/liveAnchor"
        );
        assert_eq!(
            USER_GUARDS_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-ucenter/user/guards"
        );
    }
}
