//! 直播间 H5 详情、观众信息、醒目留言与高能榜接口
//!
//! 参考 PiliPlus `LiveHttp` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::ids::RoomId;
use crate::live::client::LiveClient;
use crate::live::feed::{APP_BUILD, APP_STATISTICS, APP_VERSION};
use crate::login::login_action::app_sms::AppSignParams;
use crate::sign::app::AppSigner;
use crate::{BilibiliRequest, BpiError, BpiResult};

const H5_INFO_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/getH5InfoByRoom";
const INFO_BY_USER_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/getInfoByUser";
const ROOM_ENTRY_ACTION_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/roomEntryAction";
const SUPER_CHAT_LIST_ENDPOINT: &str =
    "https://api.live.bilibili.com/av/v1/SuperChat/getMessageList";
const SUPER_CHAT_REPORT_ENDPOINT: &str = "https://api.live.bilibili.com/av/v1/SuperChat/report";
const CONTRIBUTION_RANK_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/general-interface/v1/rank/queryContributionRank";
const DM_REPORT_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-ucenter/v1/dMReport/Report";
const GUARD_CARD_ALL_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-ucenter/v1/guard/MainGuardCardAll";
const USER_SILENT_ENDPOINT: &str = "https://api.live.bilibili.com/liveact/user_silent";
const SHIELD_USER_ENDPOINT: &str = "https://api.live.bilibili.com/liveact/shield_user";
const LIKE_REPORT_V3_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-ucenter/v1/like_info_v3/like/likeReportV3";
const LIVE_FEEDBACK_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/app-interface/v2/index/feedback";

/// `/xlive/web-room/v1/index/getH5InfoByRoom` 返回的载荷。
///
/// 结构层级较深且随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveH5RoomInfo {
    /// 直播间信息。
    #[serde(default)]
    pub room_info: Option<serde_json::Value>,
    /// 主播信息。
    #[serde(default)]
    pub anchor_info: Option<serde_json::Value>,
}

/// `/xlive/web-room/v1/index/getInfoByUser` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveUserInRoomInfo {
    /// 观众在房间内的属性（弹幕颜色、勋章等）。
    #[serde(default)]
    pub property: Option<serde_json::Value>,
    /// 观众的粉丝勋章信息。
    #[serde(default)]
    pub medal: Option<serde_json::Value>,
    /// 屏蔽设置。
    #[serde(default)]
    pub shield_info: Option<serde_json::Value>,
}

/// `/av/v1/SuperChat/getMessageList` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveSuperChatList {
    /// 醒目留言列表。
    #[serde(default)]
    pub list: Option<Vec<serde_json::Value>>,
}

/// `/xlive/general-interface/v1/rank/queryContributionRank` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LiveContributionRank {
    /// 榜单条目。
    #[serde(default)]
    pub item: Vec<serde_json::Value>,
    /// 上榜人数。
    #[serde(default)]
    pub count: i64,
    /// 当前用户排名信息。
    #[serde(default)]
    pub own_info: Option<serde_json::Value>,
}

/// 以直播间号为唯一参数的查询。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveRoomIdParams {
    room_id: RoomId,
}

impl LiveRoomIdParams {
    /// 使用直播间真实号创建参数。
    pub fn new(room_id: RoomId) -> Self {
        Self { room_id }
    }

    fn room_id_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("room_id", self.room_id.to_string())]
    }
}

/// 大航海（舰长）列表参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveGuardCardParams {
    ruid: u64,
    page: u32,
}

impl LiveGuardCardParams {
    /// 使用主播 mid 创建参数。
    ///
    /// # Errors
    ///
    /// 主播 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(ruid: u64) -> BpiResult<Self> {
        if ruid == 0 {
            return Err(BpiError::invalid_parameter("ruid", "id must be non-zero"));
        }

        Ok(Self { ruid, page: 1 })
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
            ("ruid", self.ruid.to_string()),
            ("page", self.page.to_string()),
            ("page_size", "20".to_string()),
        ]
    }
}

/// 直播间弹幕屏蔽等级设置参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSilentLevelParams {
    kind: String,
    level: u32,
}

impl LiveSilentLevelParams {
    /// 创建屏蔽等级设置参数。
    ///
    /// # Errors
    ///
    /// 屏蔽类型为空或等级为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(kind: impl Into<String>, level: u32) -> BpiResult<Self> {
        let kind = kind.into();
        if kind.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "type",
                "type must not be empty",
            ));
        }
        if level == 0 {
            return Err(BpiError::invalid_parameter(
                "level",
                "level must be greater than zero",
            ));
        }

        Ok(Self { kind, level })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("type", self.kind.clone()),
            ("level", self.level.to_string()),
            ("csrf", csrf.to_string()),
            ("csrf_token", csrf.to_string()),
        ]
    }
}

/// 屏蔽或取消屏蔽用户弹幕参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveShieldUserParams {
    uid: u64,
    room_id: RoomId,
    kind: i32,
}

impl LiveShieldUserParams {
    /// 创建屏蔽用户参数。
    ///
    /// # Errors
    ///
    /// 目标 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(uid: u64, room_id: RoomId, kind: i32) -> BpiResult<Self> {
        if uid == 0 {
            return Err(BpiError::invalid_parameter("uid", "id must be non-zero"));
        }

        Ok(Self { uid, room_id, kind })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("uid", self.uid.to_string()),
            ("roomid", self.room_id.to_string()),
            ("type", self.kind.to_string()),
            ("csrf", csrf.to_string()),
            ("csrf_token", csrf.to_string()),
        ]
    }
}

/// 直播间点赞上报参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveLikeReportParams {
    room_id: RoomId,
    uid: u64,
    anchor_id: Option<u64>,
}

impl LiveLikeReportParams {
    /// 创建点赞上报参数。
    ///
    /// # Errors
    ///
    /// 用户 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(room_id: RoomId, uid: u64) -> BpiResult<Self> {
        if uid == 0 {
            return Err(BpiError::invalid_parameter("uid", "id must be non-zero"));
        }

        Ok(Self {
            room_id,
            uid,
            anchor_id: None,
        })
    }

    /// 指定主播 mid。
    pub fn anchor_id(mut self, anchor_id: u64) -> Self {
        self.anchor_id = Some(anchor_id);
        self
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("click_time", "1".to_string()),
            ("room_id", self.room_id.to_string()),
            ("uid", self.uid.to_string()),
            ("web_location", "444.8".to_string()),
            ("csrf", csrf.to_string()),
        ];
        if let Some(anchor_id) = self.anchor_id {
            pairs.push(("anchor_id", anchor_id.to_string()));
        }
        pairs
    }
}

/// 醒目留言举报参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSuperChatReportParams {
    id: u64,
    room_id: RoomId,
    uid: u64,
    msg: String,
    reason: String,
}

impl LiveSuperChatReportParams {
    /// 创建 SC 举报参数。
    ///
    /// # Errors
    ///
    /// SC id 为 0 或消息/理由为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        id: u64,
        room_id: RoomId,
        uid: u64,
        msg: impl Into<String>,
        reason: impl Into<String>,
    ) -> BpiResult<Self> {
        if id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }
        let msg = msg.into();
        let reason = reason.into();
        if msg.trim().is_empty() {
            return Err(BpiError::invalid_parameter("msg", "msg must not be empty"));
        }
        if reason.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "reason",
                "reason must not be empty",
            ));
        }

        Ok(Self {
            id,
            room_id,
            uid,
            msg,
            reason,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("id", self.id.to_string()),
            ("roomid", self.room_id.to_string()),
            ("uid", self.uid.to_string()),
            ("msg", self.msg.clone()),
            ("reason", self.reason.clone()),
            ("reason_id", self.reason.clone()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 直播推荐反馈（不感兴趣）参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveFeedbackParams {
    id: String,
    id_type: String,
    room_id: RoomId,
    page: u32,
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl LiveFeedbackParams {
    /// 创建反馈参数。
    ///
    /// # Errors
    ///
    /// 对象 id 或类型为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        id: impl Into<String>,
        id_type: impl Into<String>,
        room_id: RoomId,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let id = id.into();
        let id_type = id_type.into();
        if id.trim().is_empty() || id_type.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "id",
                "id and id_type must not be empty",
            ));
        }

        Ok(Self {
            id,
            id_type,
            room_id,
            page: 1,
            app_sign,
            access_key: None,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::page`] 或 [`Self::access_key`]）
    /// 不会反映到签名上。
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
    pub fn new_signed(
        id: impl Into<String>,
        id_type: impl Into<String>,
        room_id: RoomId,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            id,
            id_type,
            room_id,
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

    /// 附加反馈账号 access_key。
    ///
    /// 应作为 builder 的最后一步调用（在 [`Self::sign_with`] 之前），
    /// 使该参数参与签名。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("id", self.id.clone()),
            ("id_type", self.id_type.clone()),
            ("room_id", self.room_id.to_string()),
            ("type", "dislike".to_string()),
            ("page", self.page.to_string()),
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

/// `/xlive/general-interface/v1/rank/queryContributionRank` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveContributionRankParams {
    room_id: RoomId,
    ruid: u64,
    page: u32,
    page_size: u32,
}

impl LiveContributionRankParams {
    /// 使用直播间号与主播 mid 创建参数。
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
            page_size: 100,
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
            ("type", "online_rank".to_string()),
            ("switch", "contribution_rank".to_string()),
        ]
    }
}

/// `/xlive/web-ucenter/v1/dMReport/Report` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveDanmakuReportParams {
    room_id: RoomId,
    /// 被举报弹幕的原始上报串（来自弹幕流的 `id` 字段）。
    id: String,
    reason: u32,
}

impl LiveDanmakuReportParams {
    /// 创建直播弹幕举报参数。
    ///
    /// # Errors
    ///
    /// 弹幕标识为空或举报理由为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(room_id: RoomId, id: impl Into<String>, reason: u32) -> BpiResult<Self> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(BpiError::invalid_parameter("id", "id must not be empty"));
        }
        if reason == 0 {
            return Err(BpiError::invalid_parameter(
                "reason",
                "value must be greater than zero",
            ));
        }

        Ok(Self {
            room_id,
            id,
            reason,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("roomid", self.room_id.to_string()),
            ("id", self.id.clone()),
            ("reason", self.reason.to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> LiveClient<'a> {
    /// 获取直播间 H5 详情（房间与主播信息）。
    pub async fn h5_room_info(&self, params: LiveRoomIdParams) -> BpiResult<LiveH5RoomInfo> {
        self.client
            .get(H5_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.room_id_query_pairs())
            .send_bpi_payload("live.h5_room_info")
            .await
    }

    /// 获取当前账号在直播间内的信息（勋章、屏蔽设置等）。
    pub async fn user_in_room_info(
        &self,
        params: LiveRoomIdParams,
    ) -> BpiResult<LiveUserInRoomInfo> {
        self.client
            .get(INFO_BY_USER_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.room_id_query_pairs())
            .send_bpi_payload("live.user_in_room_info")
            .await
    }

    /// 上报进入直播间事件。
    pub async fn room_entry_action(&self, params: LiveRoomIdParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(ROOM_ENTRY_ACTION_ENDPOINT)
            .with_bilibili_headers()
            .form(&[
                ("room_id", params.room_id_query_pairs()[0].1.clone()),
                ("platform", "pc".to_string()),
                ("csrf_token", csrf.clone()),
                ("csrf", csrf),
            ])
            .send_bpi_optional_payload::<serde_json::Value>("live.room_entry_action")
            .await
            .map(|_| ())
    }

    /// 获取直播间的醒目留言（SC）列表。
    pub async fn super_chat_list(&self, params: LiveRoomIdParams) -> BpiResult<LiveSuperChatList> {
        self.client
            .get(SUPER_CHAT_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.room_id_query_pairs())
            .send_bpi_payload("live.super_chat_list")
            .await
    }

    /// 获取直播间高能榜（贡献榜）。
    pub async fn contribution_rank(
        &self,
        params: LiveContributionRankParams,
    ) -> BpiResult<LiveContributionRank> {
        self.client
            .get(CONTRIBUTION_RANK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.contribution_rank")
            .await
    }

    /// 举报直播弹幕。
    pub async fn report_danmaku(&self, params: LiveDanmakuReportParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(DM_REPORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("live.report_danmaku")
            .await
            .map(|_| ())
    }

    /// 获取主播的大航海（舰长/提督/总督）列表。
    pub async fn guard_card_all(
        &self,
        params: LiveGuardCardParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(GUARD_CARD_ALL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.guard_card_all")
            .await
    }

    /// 设置直播间弹幕屏蔽等级。
    pub async fn set_silent_level(&self, params: LiveSilentLevelParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(USER_SILENT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("live.set_silent_level")
            .await
            .map(|_| ())
    }

    /// 屏蔽或取消屏蔽某用户的直播弹幕。
    pub async fn shield_user(&self, params: LiveShieldUserParams) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SHIELD_USER_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("live.shield_user")
            .await
    }

    /// 上报一次直播间点赞。
    pub async fn like_report(&self, params: LiveLikeReportParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_form = self
            .client
            .sign_wbi_params(params.form_pairs(&csrf))
            .await?;

        self.client
            .post(LIKE_REPORT_V3_ENDPOINT)
            .with_bilibili_headers()
            .form(&signed_form)
            .send_bpi_optional_payload::<serde_json::Value>("live.like_report")
            .await
            .map(|_| ())
    }

    /// 举报一条醒目留言（SC）。
    pub async fn report_super_chat(&self, params: LiveSuperChatReportParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SUPER_CHAT_REPORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("live.report_super_chat")
            .await
            .map(|_| ())
    }

    /// 对直播推荐内容提交"不感兴趣"反馈。
    pub async fn feedback(&self, params: LiveFeedbackParams) -> BpiResult<()> {
        self.client
            .get(LIVE_FEEDBACK_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("live.feedback")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room_id() -> BpiResult<RoomId> {
        RoomId::new(1_016_818)
    }

    #[test]
    fn contribution_rank_params_include_rank_type() -> BpiResult<()> {
        let params = LiveContributionRankParams::new(room_id()?, 2)?;
        let pairs = params.query_pairs();

        assert!(pairs.contains(&("type", "online_rank".to_string())));
        assert!(pairs.contains(&("switch", "contribution_rank".to_string())));
        Ok(())
    }

    #[test]
    fn contribution_rank_params_reject_zero_ruid() -> BpiResult<()> {
        assert!(LiveContributionRankParams::new(room_id()?, 0).is_err());
        Ok(())
    }

    #[test]
    fn danmaku_report_params_duplicate_csrf() -> BpiResult<()> {
        let params = LiveDanmakuReportParams::new(room_id()?, "dm-id", 3)?;
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("csrf_token", "csrf-token".to_string())));
        assert!(form.contains(&("csrf", "csrf-token".to_string())));
        Ok(())
    }

    #[test]
    fn feedback_params_include_app_defaults() -> BpiResult<()> {
        let params = LiveFeedbackParams::new(
            "id-1",
            "room",
            room_id()?,
            AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")?,
        )?;
        let pairs = params.query_pairs();

        assert!(pairs.contains(&("type", "dislike".to_string())));
        assert!(pairs.contains(&("actionKey", "appkey".to_string())));
        assert!(pairs.contains(&("channel", "master".to_string())));
        assert!(pairs.contains(&("s_locale", "zh_CN".to_string())));
        assert!(pairs.contains(&("mobi_app", "android".to_string())));
        Ok(())
    }

    #[test]
    fn feedback_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LiveFeedbackParams::new_signed("id-1", "room", room_id()?, &signer, ts)?;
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
    fn feedback_access_key_participates_in_signature() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let with_key = LiveFeedbackParams::new_signed("id-1", "room", room_id()?, &signer, ts)?
            .access_key("ak")
            .sign_with(&signer, ts)?;
        let without_key =
            LiveFeedbackParams::new_signed("id-1", "room", room_id()?, &signer, ts)?;

        assert_ne!(with_key.app_sign.sign, without_key.app_sign.sign);
        Ok(())
    }

    #[test]
    fn live_extra_endpoints_match_documented_urls() {
        assert_eq!(
            H5_INFO_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v1/index/getH5InfoByRoom"
        );
        assert_eq!(
            INFO_BY_USER_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v1/index/getInfoByUser"
        );
        assert_eq!(
            SUPER_CHAT_LIST_ENDPOINT,
            "https://api.live.bilibili.com/av/v1/SuperChat/getMessageList"
        );
        assert_eq!(
            CONTRIBUTION_RANK_ENDPOINT,
            "https://api.live.bilibili.com/xlive/general-interface/v1/rank/queryContributionRank"
        );
    }
}
