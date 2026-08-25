use serde::{Deserialize, Serialize};

use super::recommend::Dimension;
use crate::ids::{Aid, Bvid, Cid, Mid};

/// `/x/web-interface/view` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoView {
    /// AV 数字视频 ID。
    pub aid: Aid,
    /// BV 字符串视频 ID。
    pub bvid: Bvid,
    /// 视频分 P 数。
    pub videos: u32,
    /// 视频标题。
    pub title: String,
    /// 视频封面 URL。
    pub pic: String,
    /// 视频发布时间（unix 秒）。
    #[serde(default)]
    pub pubdate: i64,
    /// UP 主信息。
    pub owner: VideoOwner,
    /// 视频统计。
    pub stat: VideoStat,
    /// 默认内容或分 P ID。
    pub cid: Cid,
    /// 分 P 列表。
    #[serde(default)]
    pub pages: Vec<VideoPage>,
    /// 视频所属合集（`ugc_season`，仅当视频在合集内时存在）。B 站 web 合集 /
    /// 视频页合集标签均来自此字段：`sections[].episodes[]` 即合集内全部视频
    /// （含当前视频），宿主据此展示合集标题并在合集内切换视频。
    #[serde(default)]
    pub ugc_season: Option<VideoUgcSeason>,
}

/// 视频 view 载荷中嵌入的合集（`ugc_season`）信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoUgcSeason {
    /// 合集 ID。
    pub id: u64,
    /// 合集标题。
    pub title: String,
    /// 合集封面。
    #[serde(default)]
    pub cover: String,
    /// UP 主 member ID。
    pub mid: Mid,
    /// 合集简介。
    #[serde(default)]
    pub intro: String,
    /// 分集数（ep_count，含全部 section 的 episode 数）。
    #[serde(default)]
    pub ep_count: u32,
    /// 分集（section）列表。常见单 section；多 section 用于"系列"型合集。
    #[serde(default)]
    pub sections: Vec<VideoUgcSeasonSection>,
}

/// 合集中的一段分集（section）。单 section 合集 = 一个 section 内含全部视频。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoUgcSeasonSection {
    /// section 标题。
    #[serde(default)]
    pub title: String,
    /// 该 section 内的视频列表（episodes）。
    #[serde(default)]
    pub episodes: Vec<VideoUgcSeasonEpisode>,
}

/// 合集内的单个视频（episode）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoUgcSeasonEpisode {
    /// AV 数字视频 ID。
    pub aid: Aid,
    /// BV 字符串视频 ID。
    pub bvid: Bvid,
    /// 默认分 P 的 CID。
    pub cid: Cid,
    /// 视频标题（episode 标题；有 arc 时通常与 arc.title 一致）。
    #[serde(default)]
    pub title: String,
    // 注意：B 站此处返回的 `page` 是**对象**（{cid,page,from,part,…} 单 P
    // 信息，实测 2026-08），不是数字。模型不需要它——不声明字段即可
    // （serde 默认忽略未知键）。曾误声明为 `page: u32` 导致合集视频
    // 解码失败（invalid type: map, expected u32）——只有合集视频受影响，
    // 表现为"有的视频打得开、有的整个内容出不来"。
    /// 该视频的封面/时长等（arc 内嵌）。
    #[serde(default)]
    pub arc: Option<VideoUgcSeasonEpisodeArc>,
}

/// 合集内单个视频的封面/时长载荷（episode.arc）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoUgcSeasonEpisodeArc {
    /// 视频标题（arc.title）。
    #[serde(default)]
    pub title: String,
    /// 封面图片 URL。
    #[serde(default)]
    pub pic: String,
    /// 视频时长，单位秒。
    #[serde(default)]
    pub duration: u64,
}

/// `/x/web-interface/view/detail` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoDetail {
    /// 主视频 view 载荷。
    #[serde(rename = "View")]
    pub view: VideoView,
    /// 视频关联标签。
    #[serde(default, rename = "Tags")]
    pub tags: Vec<VideoTag>,
    /// Bilibili 推荐场景返回的相关视频。
    #[serde(default, rename = "Related")]
    pub related: Vec<VideoRelated>,
    /// UP 主卡片和空间数据。该载荷偏展示用途，因此保留原始值。
    #[serde(default, rename = "Card")]
    pub card: Option<serde_json::Value>,
    /// 评论预览数据。它会随评论场景实验变化，因此保留原始值。
    #[serde(default, rename = "Reply")]
    pub reply: Option<serde_json::Value>,
}

/// 视频 view 载荷中嵌入的 UP 主信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoOwner {
    /// UP 主 member ID。
    pub mid: Mid,
    /// UP 主显示名称。
    pub name: String,
    /// UP 主头像 URL。
    pub face: String,
}

/// 视频 view endpoint 返回的稳定统计字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoStat {
    /// AV 数字视频 ID。
    pub aid: Aid,
    /// 播放数。
    pub view: u64,
    /// 弹幕数。
    pub danmaku: u64,
    /// 回复数。
    pub reply: u64,
    /// 较新载荷中的收藏数。
    #[serde(default)]
    pub favorite: Option<u64>,
    /// 部分载荷中观察到的收藏数字段别名。
    #[serde(default)]
    pub fav: Option<u64>,
    /// 投币数。
    pub coin: u64,
    /// 分享数。
    pub share: u64,
    /// 点赞数。
    pub like: u64,
}

/// 多 P 视频中的一个分 P。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoPage {
    /// 内容或分 P ID。
    pub cid: Cid,
    /// 从 1 开始的分 P 索引。
    pub page: u32,
    /// 分 P 标题。
    pub part: String,
    /// 时长，单位秒。
    pub duration: u64,
    /// 视频横竖屏信息（对齐 PiliPlus `ab2cWithDimension`，用于判断竖屏/横屏）。
    #[serde(default)]
    pub dimension: Option<Dimension>,
}

/// detail endpoint 返回的一个视频标签。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoTag {
    /// 标签 ID。
    pub tag_id: u64,
    /// 标签显示名称。
    #[serde(default)]
    pub tag_name: String,
    /// 可选标签跳转 URL。
    #[serde(default)]
    pub jump_url: String,
}

/// detail endpoint 返回的相关视频稳定字段。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoRelated {
    /// AV 数字视频 ID。
    pub aid: Aid,
    /// BV 字符串视频 ID。
    pub bvid: Bvid,
    /// 相关视频标题。
    #[serde(default)]
    pub title: String,
    /// Bilibili 返回时的默认内容或分 P ID。
    #[serde(default)]
    pub cid: Option<Cid>,
    /// 存在时的 UP 主信息。
    #[serde(default)]
    pub owner: Option<VideoOwner>,
    /// 存在时的视频统计。
    #[serde(default)]
    pub stat: Option<VideoStat>,
}
