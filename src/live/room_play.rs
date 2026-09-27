//! 直播间初始化、基本信息与新版直播流地址接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/live)

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::ids::{Mid, RoomId};
use crate::live::client::LiveClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const ROOM_PLAY_INFO_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v2/index/getRoomPlayInfo";
const ROOM_INIT_ENDPOINT: &str = "https://api.live.bilibili.com/room/v1/Room/room_init";
const ROOM_INFO_OLD_ENDPOINT: &str = "https://api.live.bilibili.com/room/v1/Room/getRoomInfoOld";
const STATUS_INFO_BY_UIDS_ENDPOINT: &str =
    "https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids";
const ROOM_BASE_INFO_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/getRoomBaseInfo";
const MASTER_INFO_ENDPOINT: &str = "https://api.live.bilibili.com/live_user/v1/Master/info";
const ANCHOR_IN_ROOM_ENDPOINT: &str =
    "https://api.live.bilibili.com/live_user/v1/UserInfo/get_anchor_in_room";
const DANMAKU_HISTORY_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/dM/gethistory";

/// 直播流传输协议。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStreamProtocol {
    /// 传统 HTTP-FLV 流。
    HttpStream,
    /// HLS 流。
    HttpHls,
}

impl LiveStreamProtocol {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::HttpStream => "0",
            Self::HttpHls => "1",
        }
    }
}

/// 直播流封装格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStreamFormat {
    /// FLV 封装。
    Flv,
    /// TS 封装。
    Ts,
    /// fMP4 封装。
    Fmp4,
}

impl LiveStreamFormat {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::Flv => "0",
            Self::Ts => "1",
            Self::Fmp4 => "2",
        }
    }
}

/// 直播流视频编码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStreamCodec {
    /// H.264 编码。
    Avc,
    /// H.265 编码。
    Hevc,
}

impl LiveStreamCodec {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::Avc => "0",
            Self::Hevc => "1",
        }
    }
}

/// 单条直播流地址。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveStreamUrlInfo {
    /// 流服务器域名。
    #[serde(default)]
    pub host: String,
    /// 拼接在 `base_url` 之后的鉴权参数。
    #[serde(default)]
    pub extra: String,
    /// 地址有效期，单位为秒。
    #[serde(default)]
    pub stream_ttl: i64,
}

/// 某一编码下的可用地址与清晰度。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveStreamCodecInfo {
    /// 编码名称，例如 `avc`、`hevc`。
    #[serde(default)]
    pub codec_name: String,
    /// 当前清晰度编码。
    #[serde(default)]
    pub current_qn: i32,
    /// 可选清晰度编码列表。
    #[serde(default)]
    pub accept_qn: Vec<i32>,
    /// 地址前缀。
    #[serde(default)]
    pub base_url: String,
    /// 可用的流服务器列表。
    #[serde(default)]
    pub url_info: Vec<LiveStreamUrlInfo>,
}

impl LiveStreamCodecInfo {
    /// 拼接第一个可用的完整播放地址。
    pub fn first_url(&self) -> Option<String> {
        self.url_info
            .first()
            .map(|info| format!("{}{}{}", info.host, self.base_url, info.extra))
    }
}

/// 某一封装格式下的编码列表。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveStreamFormatInfo {
    /// 封装格式名称，例如 `flv`、`fmp4`。
    #[serde(default)]
    pub format_name: String,
    /// 该格式下的编码列表。
    #[serde(default)]
    pub codec: Vec<LiveStreamCodecInfo>,
}

/// 某一协议下的格式列表。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveStreamProtocolInfo {
    /// 协议名称，例如 `http_stream`、`http_hls`。
    #[serde(default)]
    pub protocol_name: String,
    /// 该协议下的封装格式列表。
    #[serde(default)]
    pub format: Vec<LiveStreamFormatInfo>,
}

/// 清晰度编码与描述的对应关系。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveQualityDescription {
    /// 清晰度编码。
    #[serde(default)]
    pub qn: i32,
    /// 清晰度名称。
    #[serde(default)]
    pub desc: String,
}

/// 直播流地址集合。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivePlayUrl {
    /// 直播内容 ID。
    #[serde(default)]
    pub cid: i64,
    /// 全部清晰度描述。
    #[serde(default)]
    pub g_qn_desc: Vec<LiveQualityDescription>,
    /// 按协议分组的流地址。
    #[serde(default)]
    pub stream: Vec<LiveStreamProtocolInfo>,
}

/// 直播流地址容器。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivePlayUrlInfo {
    /// 播放器配置 JSON 串。
    #[serde(default)]
    pub conf_json: String,
    /// 实际地址集合，直播未开始时可能为 `null`。
    #[serde(default)]
    pub playurl: Option<LivePlayUrl>,
}

/// `/xlive/web-room/v2/index/getRoomPlayInfo` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveRoomPlayInfo {
    /// 直播间真实 ID。
    #[serde(default)]
    pub room_id: u64,
    /// 直播间短号。
    #[serde(default)]
    pub short_id: u64,
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 直播状态，`1` 表示直播中。
    #[serde(default)]
    pub live_status: i32,
    /// 开播时间戳。
    #[serde(default)]
    pub live_time: i64,
    /// 是否隐藏。
    #[serde(default)]
    pub is_hidden: bool,
    /// 是否锁定。
    #[serde(default)]
    pub is_locked: bool,
    /// 是否竖屏。
    #[serde(default)]
    pub is_portrait: bool,
    /// 是否加密。
    #[serde(default)]
    pub encrypted: bool,
    /// 加密房间是否已通过密码验证。
    #[serde(default)]
    pub pwd_verified: bool,
    /// 流地址信息。
    #[serde(default)]
    pub playurl_info: Option<LivePlayUrlInfo>,
}

impl LiveRoomPlayInfo {
    /// 取出第一个可用的播放地址。
    pub fn first_stream_url(&self) -> Option<String> {
        self.playurl_info
            .as_ref()?
            .playurl
            .as_ref()?
            .stream
            .iter()
            .flat_map(|protocol| protocol.format.iter())
            .flat_map(|format| format.codec.iter())
            .find_map(LiveStreamCodecInfo::first_url)
    }
}

/// `/room/v1/Room/room_init` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveRoomInit {
    /// 直播间真实 ID。
    pub room_id: u64,
    /// 直播间短号，`0` 表示没有短号。
    #[serde(default)]
    pub short_id: u64,
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 直播状态。
    #[serde(default)]
    pub live_status: i32,
    /// 开播时间戳。
    #[serde(default)]
    pub live_time: i64,
    /// 是否隐藏。
    #[serde(default)]
    pub is_hidden: bool,
    /// 是否锁定。
    #[serde(default)]
    pub is_locked: bool,
    /// 是否竖屏。
    #[serde(default)]
    pub is_portrait: bool,
    /// 是否加密。
    #[serde(default)]
    pub encrypted: bool,
    /// 加密房间是否已通过密码验证。
    #[serde(default)]
    pub pwd_verified: bool,
    /// 是否为特殊直播间。
    #[serde(default)]
    pub is_sp: i32,
    /// 特殊直播间标志。
    #[serde(default)]
    pub special_type: i32,
}

/// `/room/v1/Room/getRoomInfoOld` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveRoomInfoOld {
    /// 直播间号，`0` 表示该用户没有直播间。
    #[serde(default)]
    pub roomid: u64,
    /// 房间号（短号）。
    #[serde(default)]
    pub roomstatus: i32,
    /// 直播状态。
    #[serde(default, rename = "liveStatus")]
    pub live_status: i32,
    /// 直播间地址。
    #[serde(default)]
    pub url: String,
    /// 直播间标题。
    #[serde(default)]
    pub title: String,
    /// 直播间封面。
    #[serde(default)]
    pub cover: String,
    /// 在线人数。
    #[serde(default)]
    pub online: i64,
}

/// 批量查询返回的单个直播间状态。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveRoomStatus {
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 直播间号。
    #[serde(default)]
    pub room_id: u64,
    /// 直播状态。
    #[serde(default)]
    pub live_status: i32,
    /// 直播间标题。
    #[serde(default)]
    pub title: String,
    /// 主播昵称。
    #[serde(default)]
    pub uname: String,
    /// 直播间封面。
    #[serde(default)]
    pub cover_from_user: String,
    /// 分区名称。
    #[serde(default)]
    pub area_v2_name: String,
    /// 在线人数。
    #[serde(default)]
    pub online: i64,
}

/// `/xlive/web-room/v1/index/getRoomBaseInfo` 中的单个直播间条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveRoomBaseInfo {
    /// 直播间号。
    #[serde(default)]
    pub room_id: u64,
    /// 直播间短号。
    #[serde(default)]
    pub short_id: u64,
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 主播昵称。
    #[serde(default)]
    pub uname: String,
    /// 直播间标题。
    #[serde(default)]
    pub title: String,
    /// 直播间封面。
    #[serde(default)]
    pub cover: String,
    /// 直播状态。
    #[serde(default)]
    pub live_status: i32,
    /// 分区名称。
    #[serde(default)]
    pub area_name: String,
    /// 直播间地址。
    #[serde(default)]
    pub live_url: String,
    /// 关注人数。
    #[serde(default)]
    pub attention: i64,
}

/// `/xlive/web-room/v1/index/getRoomBaseInfo` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveRoomBaseInfoData {
    /// 以直播间号为键的结果集合。
    #[serde(default)]
    pub by_room_ids: HashMap<String, LiveRoomBaseInfo>,
}

/// 主播基础资料。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveMasterProfile {
    /// 主播 mid。
    #[serde(default)]
    pub uid: u64,
    /// 主播昵称。
    #[serde(default)]
    pub uname: String,
    /// 主播头像。
    #[serde(default)]
    pub face: String,
    /// 性别。
    #[serde(default)]
    pub gender: i32,
    /// 个人简介。
    #[serde(default)]
    pub sign: String,
}

/// `/live_user/v1/Master/info` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveMasterInfo {
    /// 主播资料。
    pub info: LiveMasterProfile,
    /// 直播间号。
    #[serde(default)]
    pub room_id: u64,
    /// 粉丝数。
    #[serde(default)]
    pub follower_num: i64,
    /// 主播等级。
    #[serde(default)]
    pub medal_name: String,
    /// 累计开播场次。
    #[serde(default)]
    pub room_news: Option<serde_json::Value>,
}

/// `/live_user/v1/UserInfo/get_anchor_in_room` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveAnchorInRoom {
    /// 主播基础信息。
    #[serde(default)]
    pub info: Option<serde_json::Value>,
    /// 主播等级信息。
    #[serde(default)]
    pub level: Option<serde_json::Value>,
}

/// 历史弹幕条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveHistoryDanmaku {
    /// 发送者昵称。
    #[serde(default)]
    pub nickname: String,
    /// 发送者 mid。
    #[serde(default)]
    pub uid: u64,
    /// 弹幕正文。
    #[serde(default)]
    pub text: String,
    /// 发送时间文本。
    #[serde(default)]
    pub timeline: String,
}

/// `/xlive/web-room/v1/dM/gethistory` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveDanmakuHistory {
    /// 房管弹幕。
    #[serde(default)]
    pub admin: Vec<LiveHistoryDanmaku>,
    /// 普通弹幕。
    #[serde(default)]
    pub room: Vec<LiveHistoryDanmaku>,
}

/// `/xlive/web-room/v2/index/getRoomPlayInfo` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveRoomPlayInfoParams {
    room_id: RoomId,
    protocol: Vec<LiveStreamProtocol>,
    format: Vec<LiveStreamFormat>,
    codec: Vec<LiveStreamCodec>,
    qn: i32,
}

impl LiveRoomPlayInfoParams {
    /// 创建默认的 Web 端取流参数：HTTP-FLV + HLS、FLV + fMP4、AVC 编码。
    pub fn new(room_id: RoomId) -> Self {
        Self {
            room_id,
            protocol: vec![LiveStreamProtocol::HttpStream, LiveStreamProtocol::HttpHls],
            format: vec![LiveStreamFormat::Flv, LiveStreamFormat::Fmp4],
            codec: vec![LiveStreamCodec::Avc],
            qn: 150,
        }
    }

    /// 覆盖需要的传输协议。
    ///
    /// # Errors
    ///
    /// 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn protocol(
        mut self,
        protocol: impl IntoIterator<Item = LiveStreamProtocol>,
    ) -> BpiResult<Self> {
        self.protocol = protocol.into_iter().collect();
        if self.protocol.is_empty() {
            return Err(BpiError::invalid_parameter(
                "protocol",
                "at least one protocol is required",
            ));
        }

        Ok(self)
    }

    /// 覆盖需要的封装格式。
    ///
    /// # Errors
    ///
    /// 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn format(mut self, format: impl IntoIterator<Item = LiveStreamFormat>) -> BpiResult<Self> {
        self.format = format.into_iter().collect();
        if self.format.is_empty() {
            return Err(BpiError::invalid_parameter(
                "format",
                "at least one format is required",
            ));
        }

        Ok(self)
    }

    /// 覆盖需要的视频编码。
    ///
    /// # Errors
    ///
    /// 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn codec(mut self, codec: impl IntoIterator<Item = LiveStreamCodec>) -> BpiResult<Self> {
        self.codec = codec.into_iter().collect();
        if self.codec.is_empty() {
            return Err(BpiError::invalid_parameter(
                "codec",
                "at least one codec is required",
            ));
        }

        Ok(self)
    }

    /// 指定清晰度编码。
    pub fn qn(mut self, qn: i32) -> Self {
        self.qn = qn;
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("room_id", self.room_id.to_string()),
            (
                "protocol",
                join_query_values(&self.protocol, LiveStreamProtocol::as_query_value),
            ),
            (
                "format",
                join_query_values(&self.format, LiveStreamFormat::as_query_value),
            ),
            (
                "codec",
                join_query_values(&self.codec, LiveStreamCodec::as_query_value),
            ),
            ("qn", self.qn.to_string()),
            ("platform", "web".to_string()),
            ("ptype", "8".to_string()),
            ("dolby", "5".to_string()),
            // 参数名是 `panoramic`（不是 `panorama`）。拼错时上游不报错，只是当
            // 未知参数忽略——全景/竖屏直播间因此拿不到对应流，且没有任何提示。
            ("panoramic", "1".to_string()),
        ]
    }
}

fn join_query_values<T: Copy>(values: &[T], to_value: fn(T) -> &'static str) -> String {
    values
        .iter()
        .map(|value| to_value(*value))
        .collect::<Vec<_>>()
        .join(",")
}

/// `/room/v1/Room/room_init` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveRoomInitParams {
    room_id: RoomId,
}

impl LiveRoomInitParams {
    /// 使用直播间短号或真实号创建参数。
    pub fn new(room_id: RoomId) -> Self {
        Self { room_id }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("id", self.room_id.to_string())]
    }

    pub(crate) fn roomid_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("roomid", self.room_id.to_string())]
    }
}

/// `/room/v1/Room/getRoomInfoOld` 与 `/live_user/v1/Master/info` 共用的 mid 参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveMasterParams {
    mid: Mid,
}

impl LiveMasterParams {
    /// 使用已验证的用户 mid 创建参数。
    pub fn new(mid: Mid) -> Self {
        Self { mid }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("mid", self.mid.to_string())]
    }

    pub(crate) fn uid_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("uid", self.mid.to_string())]
    }
}

/// `/room/v1/Room/get_status_info_by_uids` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveRoomStatusParams {
    uids: Vec<Mid>,
}

impl LiveRoomStatusParams {
    /// 创建批量直播间状态查询参数。
    ///
    /// # Errors
    ///
    /// mid 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(uids: impl IntoIterator<Item = Mid>) -> BpiResult<Self> {
        let uids: Vec<Mid> = uids.into_iter().collect();
        if uids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "uids",
                "at least one mid is required",
            ));
        }

        Ok(Self { uids })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        self.uids
            .iter()
            .map(|uid| ("uids[]", uid.to_string()))
            .collect()
    }
}

/// `/xlive/web-room/v1/index/getRoomBaseInfo` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveRoomBaseInfoParams {
    room_ids: Vec<RoomId>,
}

impl LiveRoomBaseInfoParams {
    /// 创建批量直播间基本信息查询参数。
    ///
    /// # Errors
    ///
    /// 直播间列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(room_ids: impl IntoIterator<Item = RoomId>) -> BpiResult<Self> {
        let room_ids: Vec<RoomId> = room_ids.into_iter().collect();
        if room_ids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "room_ids",
                "at least one room id is required",
            ));
        }

        Ok(Self { room_ids })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("req_biz", "web_room_componet".to_string())];
        pairs.extend(
            self.room_ids
                .iter()
                .map(|room_id| ("room_ids", room_id.to_string())),
        );
        pairs
    }
}

/// `/xlive/web-room/v1/dM/gethistory` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveDanmakuHistoryParams {
    room_id: RoomId,
}

impl LiveDanmakuHistoryParams {
    /// 使用直播间真实号创建参数。
    pub fn new(room_id: RoomId) -> Self {
        Self { room_id }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("roomid", self.room_id.to_string())]
    }
}

impl<'a> LiveClient<'a> {
    /// 获取新版直播间播放信息，包含多协议、多格式的流地址。
    pub async fn room_play_info(
        &self,
        params: LiveRoomPlayInfoParams,
    ) -> BpiResult<LiveRoomPlayInfo> {
        self.client
            .get(ROOM_PLAY_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.room_play_info")
            .await
    }

    /// 获取直播间页面初始化信息，可用于把短号解析为真实房间号。
    pub async fn room_init(&self, params: LiveRoomInitParams) -> BpiResult<LiveRoomInit> {
        self.client
            .get(ROOM_INIT_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.room_init")
            .await
    }

    /// 查询用户对应的直播间状态。
    pub async fn room_info_old(&self, params: LiveMasterParams) -> BpiResult<LiveRoomInfoOld> {
        self.client
            .get(ROOM_INFO_OLD_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.room_info_old")
            .await
    }

    /// 批量查询多个主播的直播间状态。
    pub async fn room_status_by_uids(
        &self,
        params: LiveRoomStatusParams,
    ) -> BpiResult<HashMap<String, LiveRoomStatus>> {
        self.client
            .get(STATUS_INFO_BY_UIDS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.room_status_by_uids")
            .await
    }

    /// 批量获取直播间基本信息。
    pub async fn room_base_info(
        &self,
        params: LiveRoomBaseInfoParams,
    ) -> BpiResult<LiveRoomBaseInfoData> {
        self.client
            .get(ROOM_BASE_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.room_base_info")
            .await
    }

    /// 获取主播资料与粉丝数。
    pub async fn master_info(&self, params: LiveMasterParams) -> BpiResult<LiveMasterInfo> {
        self.client
            .get(MASTER_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.uid_query_pairs())
            .send_bpi_payload("live.master_info")
            .await
    }

    /// 获取直播间内的主播信息。
    pub async fn anchor_in_room(&self, params: LiveRoomInitParams) -> BpiResult<LiveAnchorInRoom> {
        self.client
            .get(ANCHOR_IN_ROOM_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.roomid_query_pairs())
            .send_bpi_payload("live.anchor_in_room")
            .await
    }

    /// 获取直播间最近的历史弹幕。
    pub async fn danmaku_history(
        &self,
        params: LiveDanmakuHistoryParams,
    ) -> BpiResult<LiveDanmakuHistory> {
        self.client
            .get(DANMAKU_HISTORY_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("live.danmaku_history")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const TEST_ROOM_ID: u64 = 1_016_818;
    const TEST_MID: u64 = 2;

    fn room_id() -> BpiResult<RoomId> {
        RoomId::new(TEST_ROOM_ID)
    }

    fn mid() -> BpiResult<Mid> {
        Mid::new(TEST_MID)
    }

    #[test]
    fn room_play_info_params_use_web_defaults() -> BpiResult<()> {
        let params = LiveRoomPlayInfoParams::new(room_id()?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("room_id", TEST_ROOM_ID.to_string()),
                ("protocol", "0,1".to_string()),
                ("format", "0,2".to_string()),
                ("codec", "0".to_string()),
                ("qn", "150".to_string()),
                ("platform", "web".to_string()),
                ("ptype", "8".to_string()),
                ("dolby", "5".to_string()),
                ("panoramic", "1".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn room_play_info_params_allow_hevc_only() -> BpiResult<()> {
        let params = LiveRoomPlayInfoParams::new(room_id()?).codec([LiveStreamCodec::Hevc])?;

        assert!(params.query_pairs().contains(&("codec", "1".to_string())));
        Ok(())
    }

    #[test]
    fn room_play_info_params_reject_empty_codec() -> BpiResult<()> {
        let err = LiveRoomPlayInfoParams::new(room_id()?)
            .codec(Vec::<LiveStreamCodec>::new())
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "codec", .. }
        ));
        Ok(())
    }

    #[test]
    fn room_status_params_repeat_uids_key() -> BpiResult<()> {
        let params = LiveRoomStatusParams::new([mid()?, Mid::new(3)?])?;

        assert_eq!(
            params.query_pairs(),
            vec![("uids[]", "2".to_string()), ("uids[]", "3".to_string())]
        );
        Ok(())
    }

    #[test]
    fn room_status_params_reject_empty_uids() {
        let err = LiveRoomStatusParams::new(Vec::<Mid>::new()).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "uids", .. }
        ));
    }

    #[test]
    fn room_base_info_params_include_req_biz() -> BpiResult<()> {
        let params = LiveRoomBaseInfoParams::new([room_id()?])?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("req_biz", "web_room_componet".to_string()),
                ("room_ids", TEST_ROOM_ID.to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn room_play_info_envelope_extracts_first_stream_url() -> BpiResult<()> {
        let payload = ApiEnvelope::<LiveRoomPlayInfo>::from_slice(
            r#"{"code":0,"message":"0","data":{"room_id":1016818,"short_id":0,"uid":2,"live_status":1,"live_time":1700000000,"is_hidden":false,"is_locked":false,"is_portrait":false,"encrypted":false,"pwd_verified":false,"playurl_info":{"conf_json":"{}","playurl":{"cid":1016818,"g_qn_desc":[{"qn":150,"desc":"高清"}],"stream":[{"protocol_name":"http_stream","format":[{"format_name":"flv","codec":[{"codec_name":"avc","current_qn":150,"accept_qn":[150,250],"base_url":"/live-bvc/stream.flv","url_info":[{"host":"https://example.invalid","extra":"?token=1","stream_ttl":3600}]}]}]}]}}}}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.live_status, 1);
        assert_eq!(
            payload.first_stream_url().as_deref(),
            Some("https://example.invalid/live-bvc/stream.flv?token=1")
        );
        Ok(())
    }

    #[test]
    fn room_play_info_tolerates_offline_null_playurl() -> BpiResult<()> {
        let payload = ApiEnvelope::<LiveRoomPlayInfo>::from_slice(
            br#"{"code":0,"message":"0","data":{"room_id":1016818,"live_status":0,"playurl_info":null}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.live_status, 0);
        assert!(payload.first_stream_url().is_none());
        Ok(())
    }

    #[test]
    fn room_init_envelope_decodes_real_room_id() -> BpiResult<()> {
        let payload = ApiEnvelope::<LiveRoomInit>::from_slice(
            br#"{"code":0,"msg":"ok","message":"ok","data":{"room_id":1016818,"short_id":103,"uid":2,"live_status":1,"live_time":0,"is_hidden":false,"is_locked":false,"is_portrait":false,"encrypted":false,"pwd_verified":false,"is_sp":0,"special_type":0}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.room_id, TEST_ROOM_ID);
        assert_eq!(payload.short_id, 103);
        Ok(())
    }

    #[test]
    fn room_status_envelope_decodes_keyed_map() -> BpiResult<()> {
        let payload = ApiEnvelope::<HashMap<String, LiveRoomStatus>>::from_slice(
            br#"{"code":0,"message":"0","data":{"2":{"uid":2,"room_id":1016818,"live_status":1,"title":"t","uname":"u","cover_from_user":"","area_v2_name":"","online":10}}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.len(), 1);
        assert_eq!(payload["2"].room_id, TEST_ROOM_ID);
        Ok(())
    }

    #[test]
    fn danmaku_history_envelope_decodes_room_messages() -> BpiResult<()> {
        let payload = ApiEnvelope::<LiveDanmakuHistory>::from_slice(
            br#"{"code":0,"message":"0","data":{"admin":[],"room":[{"nickname":"u","uid":2,"text":"hello","timeline":"2024-01-01 00:00:00"}]}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.room.len(), 1);
        assert_eq!(payload.room[0].text, "hello");
        Ok(())
    }

    #[test]
    fn live_room_endpoints_match_documented_urls() {
        assert_eq!(
            ROOM_PLAY_INFO_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v2/index/getRoomPlayInfo"
        );
        assert_eq!(
            ROOM_INIT_ENDPOINT,
            "https://api.live.bilibili.com/room/v1/Room/room_init"
        );
        assert_eq!(
            STATUS_INFO_BY_UIDS_ENDPOINT,
            "https://api.live.bilibili.com/room/v1/Room/get_status_info_by_uids"
        );
        assert_eq!(
            ROOM_BASE_INFO_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v1/index/getRoomBaseInfo"
        );
        assert_eq!(
            MASTER_INFO_ENDPOINT,
            "https://api.live.bilibili.com/live_user/v1/Master/info"
        );
        assert_eq!(
            DANMAKU_HISTORY_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v1/dM/gethistory"
        );
    }
}
