use serde::{Deserialize, Serialize};

#[cfg(test)]
use super::params::{PopularSeriesOneParams, VideoPopularListParams};

// --- 获取当前热门视频列表 ---

/// 热门视频列表的页面信息。
///
/// 2026-10-07 补全字段：原先 `list` 是 `Vec<Value>`，调用方拿不到编译期帮助。
/// 字段形状来自对 `/x/web-interface/popular` 的实测。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PopularListData {
    /// 视频列表。
    #[serde(default)]
    pub list: Vec<PopularItem>,
    /// 是否有更多数据（实测最后一页为 `true`）。
    #[serde(default)]
    pub no_more: bool,
}

/// 热门列表里的单个视频。
///
/// 与 [`crate::video_ranking::ranking::RankingVideoItem`] 字段高度重合
/// （同一个 `stat` / `owner` 形状），但**分开定义**：`popular` 与
/// `ranking/v2` 是两个独立端点，B站可以只改其中一个的字段；共用一个类型
/// 就会出现"为了迁就 ranking 改了字段名，popular 那边解析挂了"。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopularItem {
    /// BV 号。
    pub bvid: String,
    /// 标题（**可能含 `<em class="keyword">` 高亮标签**，调用方渲染前要剥）。
    pub title: String,
    /// 封面 URL（`http://`）。
    pub pic: String,
    /// 时长（秒）。
    #[serde(default)]
    pub duration: i64,
    /// 投稿时间（Unix 秒）。
    #[serde(default)]
    pub pubdate: i64,
    /// 旧分区号（投稿 `tid`）。
    #[serde(default)]
    pub tid: Option<i32>,
    /// 旧分区名。
    #[serde(default)]
    pub tname: Option<String>,
    /// 短链（`bili://video/...`）。
    #[serde(default)]
    pub short_link_v2: Option<String>,
    /// 分 P 的 cid。
    #[serde(default)]
    pub cid: Option<i64>,
    /// UP 主。
    #[serde(default)]
    pub owner: Option<PopularOwner>,
    /// 计数。
    #[serde(default)]
    pub stat: Option<PopularStat>,
    /// 全量字段兜底（B站常给热门条目加 `rcmd_reason` / `cm_info` 等）。
    #[serde(flatten)]
    pub inner: serde_json::Value,
}

/// 热门条目的 UP 主。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopularOwner {
    pub mid: i64,
    /// 昵称。
    pub name: String,
}

/// 热门条目的计数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PopularStat {
    #[serde(default)]
    pub view: i64,
    #[serde(default)]
    pub danmaku: i64,
    #[serde(default)]
    pub reply: i64,
    #[serde(default)]
    pub favorite: i64,
    #[serde(default)]
    pub coin: i64,
    #[serde(default)]
    pub share: i64,
    #[serde(default)]
    pub like: i64,
}

// --- 每周必看全部列表 ---

/// 每周必看列表中的单个必看
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PopularSeriesItem {
    /// 期数
    pub number: u32,
    /// 主题
    pub subject: String,
    /// 状态，2: 已结束
    pub status: u8,
    /// 名称，如 "yyyy第n期 MM.dd - MM.dd"
    pub name: String,
}

/// 每周必看全部列表数据
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PopularSeriesListData {
    /// 全部信息列表
    pub list: Vec<PopularSeriesItem>,
}

// --- 每周必看选期详细信息 ---

/// 每周必看选期信息
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PopularSeriesConfig {
    /// 选期 ID
    pub id: u64,
    /// 选期类型
    #[serde(rename = "type")]
    pub type_name: String,
    /// 期数
    pub number: u32,
    /// 主题
    pub subject: String,
    /// 开始时间
    pub stime: u64,
    /// 结束时间
    pub etime: u64,
    /// 状态，2: 已结束
    pub status: u8,
    /// 名称
    pub name: String,
    /// 标题
    pub label: String,
    /// 提示
    pub hint: String,
    /// 颜色
    pub color: u32,
    /// 封面
    pub cover: String,
    /// 分享标题
    pub share_title: String,
    /// 分享副标题
    pub share_subtitle: String,
    /// 媒体 ID
    pub media_id: u64,
}

/// 每周必看选期详细信息数据
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PopularSeriesOneData {
    /// 选期信息
    pub config: PopularSeriesConfig,
    /// 提醒
    pub reminder: Option<String>,
    /// 选期视频列表
    pub list: Vec<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BpiClient;
    use tracing::info;

    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn test_video_popular_list() {
        let bpi = BpiClient::new().expect("client should build");
        let params = VideoPopularListParams::new()
            .with_page(1)
            .expect("page is valid")
            .with_page_size(2)
            .expect("page size is valid");
        let resp = bpi.video_ranking().popular_list(params).await;

        info!("{:?}", resp);
        assert!(resp.is_ok());

        let data = resp.unwrap();
        info!("no_more: {}", data.no_more);
        info!("first item: {:?}", data.list.first());
    }

    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn test_video_popular_series_list() {
        let bpi = BpiClient::new().expect("client should build");
        let resp = bpi.video_ranking().popular_series_list().await;

        info!("{:?}", resp);
        assert!(resp.is_ok());

        let data = resp.unwrap();
        info!("first series: {:?}", data.list.first());
    }

    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn test_video_popular_series_one() {
        let bpi = BpiClient::new().expect("client should build");
        let params = PopularSeriesOneParams::new(1).expect("number is valid");
        let resp = bpi.video_ranking().popular_series_one(params).await;

        info!("{:?}", resp);
        assert!(resp.is_ok());

        let data = resp.unwrap();
        info!("config: {:?}", data.config);
        info!("first video: {:?}", data.list.first());
    }
}
