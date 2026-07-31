//! SponsorBlock 数据结构
//!
//! 字段与枚举值对齐官方文档：
//! <https://github.com/hanydd/BilibiliSponsorBlock/wiki/API>

use serde::{Deserialize, Serialize};

/// 片段分类（对齐官方 `userStats` 的 `categoryCount` 键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SegmentType {
    /// 赞助商片段。
    #[serde(rename = "sponsor")]
    Sponsor,
    /// 自我推广。
    #[serde(rename = "selfpromo")]
    Selfpromo,
    /// 互动。
    #[serde(rename = "interaction")]
    Interaction,
    /// 片头。
    #[serde(rename = "intro")]
    Intro,
    /// 片尾。
    #[serde(rename = "outro")]
    Outro,
    /// 预览。
    #[serde(rename = "preview")]
    Preview,
    /// 音乐。
    #[serde(rename = "music_offtopic")]
    MusicOfftopic,
    /// POI 高亮。
    #[serde(rename = "poi_highlight")]
    PoiHighlight,
    /// 填充。
    #[serde(rename = "filler")]
    Filler,
    /// 独家访问。
    #[serde(rename = "exclusive_access")]
    ExclusiveAccess,
    /// 章节。
    #[serde(rename = "chapter")]
    Chapter,
}

impl SegmentType {
    /// 全部合法分类名。
    pub const ALL: &'static [&'static str] = &[
        "sponsor",
        "selfpromo",
        "interaction",
        "intro",
        "outro",
        "preview",
        "music_offtopic",
        "poi_highlight",
        "filler",
        "exclusive_access",
        "chapter",
    ];
}

/// 片段处理动作（对齐官方 `actionTypeCount` 键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionType {
    /// 跳过。
    #[serde(rename = "skip")]
    Skip,
    /// 静音。
    #[serde(rename = "mute")]
    Mute,
    /// 完整跳过（含前后）。
    #[serde(rename = "full")]
    Full,
    /// POI。
    #[serde(rename = "poi")]
    Poi,
    /// 章节。
    #[serde(rename = "chapter")]
    Chapter,
}

impl ActionType {
    /// 全部合法动作类型名。
    pub const ALL: &'static [&'static str] = &["skip", "mute", "full", "poi", "chapter"];
}

/// 单条跳过片段（对齐 `GET /api/skipSegments` 返回）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentItem {
    /// 起始和结束时间（秒），例如 `[0, 15.23]`。
    pub segment: [f64; 2],
    /// 视频 CID。
    #[serde(default)]
    pub cid: String,
    /// 片段 UUID。
    #[serde(default, rename = "UUID")]
    pub uuid: String,
    /// 片段分类。
    #[serde(default)]
    pub category: String,
    /// 片段动作类型。
    #[serde(default, rename = "actionType")]
    pub action_type: String,
    /// 该提交是否锁定。
    #[serde(default)]
    pub locked: i32,
    /// 该片段的投票数。
    #[serde(default)]
    pub votes: i64,
    /// 提交时的视频时长，未知时为 0。
    #[serde(default, rename = "videoDuration")]
    pub video_duration: f64,
}

/// 提交片段时的单个片段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostSegment {
    /// 起始和结束时间（秒）。
    pub segment: [f64; 2],
    /// 片段分类。
    pub category: SegmentType,
    /// 处理动作。
    #[serde(rename = "actionType")]
    pub action_type: ActionType,
}

impl PostSegment {
    /// 创建提交片段。
    pub fn new(segment: [f64; 2], category: SegmentType, action_type: ActionType) -> Self {
        Self {
            segment,
            category,
            action_type,
        }
    }
}

/// 提交跳过片段请求（对齐 `POST /api/skipSegments`）。
#[derive(Debug, Clone, Serialize)]
pub struct PostSkipSegmentsRequest {
    /// 视频 BVID。
    #[serde(rename = "videoID")]
    pub video_id: String,
    /// 视频 CID。
    pub cid: String,
    /// 私人用户 ID。
    #[serde(rename = "userID")]
    pub user_id: String,
    /// 发起请求的客户端和版本，例如 `PiliPlus/1.0.0`。
    #[serde(rename = "userAgent")]
    pub user_agent: String,
    /// 视频时长，用于判断视频是否经过换源。
    #[serde(rename = "videoDuration")]
    pub video_duration: f64,
    /// 片段列表。
    pub segments: Vec<PostSegment>,
}

/// 片段投票（对齐 `POST /api/voteOnSponsorTime`）。
///
/// 常规投票传 [`Self::by_type`]（0 点踩 / 1 点赞 / 20 撤销投票），
/// 修改类别传 [`Self::by_category`]，二者互斥。
#[derive(Debug, Clone)]
pub struct SponsorBlockVote {
    /// 片段 UUID。
    pub uuid: String,
    /// 投票类型（与 `category` 二选一）。
    pub vote_type: Option<i32>,
    /// 更改片段分类（与 `vote_type` 二选一）。
    pub category: Option<SegmentType>,
    /// 私人用户 ID，用于鉴权。
    pub user_id: String,
}

impl SponsorBlockVote {
    /// 创建按投票类型的投票：`0` 点踩、`1` 点赞、`20` 撤销投票。
    pub fn by_type(uuid: impl Into<String>, vote_type: i32, user_id: impl Into<String>) -> Self {
        Self {
            uuid: uuid.into(),
            vote_type: Some(vote_type),
            category: None,
            user_id: user_id.into(),
        }
    }

    /// 创建更改分类的投票。
    pub fn by_category(
        uuid: impl Into<String>,
        category: SegmentType,
        user_id: impl Into<String>,
    ) -> Self {
        Self {
            uuid: uuid.into(),
            vote_type: None,
            category: Some(category),
            user_id: user_id.into(),
        }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("UUID", self.uuid.clone()),
            ("userID", self.user_id.clone()),
        ];
        match (&self.vote_type, &self.category) {
            (Some(kind), _) => pairs.push(("type", kind.to_string())),
            (None, Some(category)) => pairs.push((
                "category",
                serde_json::to_string(category)
                    .unwrap_or_default()
                    .trim_matches('"')
                    .to_string(),
            )),
            (None, None) => {}
        }
        pairs
    }
}

/// 用户统计信息查询字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserInfoValues {
    /// 公开用户 ID。
    UserId,
    /// 用户名。
    UserName,
    /// 节省的分钟数。
    MinutesSaved,
    /// 提交片段数（不含忽略/隐藏）。
    SegmentCount,
    /// 忽略/隐藏片段数。
    IgnoredSegmentCount,
    /// 跳过次数（不含忽略/隐藏片段上的）。
    ViewCount,
    /// 忽略/隐藏片段上的跳过次数。
    IgnoredViewCount,
    /// 声誉。
    Reputation,
    /// VIP 状态。
    Vip,
}

impl UserInfoValues {
    pub(crate) fn as_value(self) -> &'static str {
        match self {
            Self::UserId => "userID",
            Self::UserName => "userName",
            Self::MinutesSaved => "minutesSaved",
            Self::SegmentCount => "segmentCount",
            Self::IgnoredSegmentCount => "ignoredSegmentCount",
            Self::ViewCount => "viewCount",
            Self::IgnoredViewCount => "ignoredViewCount",
            Self::Reputation => "reputation",
            Self::Vip => "vip",
        }
    }
}

/// 用户统计信息响应（对齐 `GET /api/userInfo`）。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct UserInfo {
    /// 公开用户 ID。
    #[serde(default, rename = "userID")]
    pub user_id: String,
    /// 用户名（未设置时与公开 ID 相同）。
    #[serde(default, rename = "userName")]
    pub user_name: String,
    /// 节省的分钟数。
    #[serde(default, rename = "minutesSaved")]
    pub minutes_saved: f64,
    /// 提交片段数（不含忽略/隐藏）。
    #[serde(default, rename = "segmentCount")]
    pub segment_count: i64,
    /// 忽略/隐藏片段数。
    #[serde(default, rename = "ignoredSegmentCount")]
    pub ignored_segment_count: i64,
    /// 跳过次数（不含忽略/隐藏片段上的）。
    #[serde(default, rename = "viewCount")]
    pub view_count: i64,
    /// 忽略/隐藏片段上的跳过次数。
    #[serde(default, rename = "ignoredViewCount")]
    pub ignored_view_count: i64,
    /// 声誉。
    #[serde(default)]
    pub reputation: f64,
    /// VIP 状态。
    #[serde(default)]
    pub vip: i32,
}

/// 视频绑定（空降参考）记录（对齐 `GET /api/portVideo` 返回）。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PortVideo {
    /// B 站视频 BVID。
    #[serde(default, rename = "bvID")]
    pub bv_id: String,
    /// 视频 CID。
    #[serde(default)]
    pub cid: String,
    /// YouTube 视频 ID。
    #[serde(default, rename = "ytbID")]
    pub ytb_id: String,
    /// 绑定记录 UUID。
    #[serde(default, rename = "UUID")]
    pub uuid: String,
    /// 绑定记录投票数。
    #[serde(default)]
    pub votes: i64,
    /// 绑定记录是否锁定。
    #[serde(default)]
    pub locked: i32,
}

/// 提交视频绑定请求（对齐 `POST /api/portVideo`，全部必填）。
#[derive(Debug, Clone, Serialize)]
pub struct PostPortVideoRequest {
    /// 视频 BVID。
    #[serde(rename = "bvID")]
    pub bv_id: String,
    /// 视频 CID。
    pub cid: String,
    /// 对应的 YouTube 视频 ID。
    #[serde(rename = "ytbID")]
    pub ytb_id: String,
    /// 私人用户 ID。
    #[serde(rename = "userID")]
    pub user_id: String,
    /// B 站视频时长（秒）。
    #[serde(rename = "biliDuration")]
    pub bili_duration: u64,
}
