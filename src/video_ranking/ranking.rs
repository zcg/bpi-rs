use serde::{Deserialize, Serialize};

#[cfg(test)]
use super::params::VideoRankingListParams;

// --- 分区号表 ---

/// B站新版一级分区（`ranking/v2` 的 `rid`）。
///
/// ⚠️ **这套 rid 与投稿的 `tid` 完全不是一回事**，混用必错：
///
/// | 分区 | `ranking/v2` 的 rid（这里） | 投稿 `tid`（`RankingVideoItem.tid`） |
/// |---|---|---|
/// | 科技 | **1012** | 36 |
/// | 音乐 | **1003** | 3 |
/// | 影视 | **1001** | 23 |
///
/// 番剧 / 国创 / 电影 / 剧集 / 综艺**不在此表**：它们是 PGC 内容，接口是
/// `/pgc/web/rank/list`（`season_type`），见 `crate::bangumi`。
///
/// 数据来源 PiliNara `RankType`（`lib/models/common/rank_type.dart`，2026 年仍在
/// 维护）。2026-10-07 用真实登录态逐个实测：**14 个 rid 全部 `code=0` /
/// 100 条**，`tname` 均为正确的二级分区名。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankingZone {
    pub rid: u32,
    pub name: &'static str,
}

/// 全部 14 个分区（顺序与 PiliNara 一致，与用户看到的侧栏顺序一致）。
///
/// 旧 rid（0/1/3/4/13/23/36/…）在这套端点上**大多 -404**，别再用。
///
/// ⚠️ 这里**不含「全站」**：全站是 `rid=0`（实测 `/ranking/v2?rid=0&type=all`
/// 返回 100 条），但它不是"某个分区"，所以不占 `ZONES` 的一格——客户端侧栏要
/// 把「全站」列在第一位时自己补（`RankingZone::name_of(0)` 返回 `"分区"`，
/// 靠它显示名字会得到错的文案）。
pub const ZONES: &[RankingZone] = &[
    RankingZone {
        rid: 1001,
        name: "影视",
    },
    RankingZone {
        rid: 1002,
        name: "娱乐",
    },
    RankingZone {
        rid: 1003,
        name: "音乐",
    },
    RankingZone {
        rid: 1004,
        name: "舞蹈",
    },
    RankingZone {
        rid: 1005,
        name: "动画",
    },
    RankingZone {
        rid: 1007,
        name: "鬼畜",
    },
    RankingZone {
        rid: 1008,
        name: "游戏",
    },
    RankingZone {
        rid: 1010,
        name: "知识",
    },
    RankingZone {
        rid: 1012,
        name: "科技",
    },
    RankingZone {
        rid: 1013,
        name: "汽车",
    },
    RankingZone {
        rid: 1014,
        name: "时尚",
    },
    RankingZone {
        rid: 1018,
        name: "运动",
    },
    RankingZone {
        rid: 1020,
        name: "美食",
    },
    RankingZone {
        rid: 1024,
        name: "动物",
    },
];

impl RankingZone {
    /// 分区名（未知 rid 返回 `"分区"`，与 `crate::video::region_name` 同款兜底）。
    pub fn name_of(rid: u32) -> &'static str {
        ZONES
            .iter()
            .find(|z| z.rid == rid)
            .map(|z| z.name)
            .unwrap_or("分区")
    }
}

// --- 获取分区视频排行榜列表 ---

/// 排行榜列表中的单个视频。
///
/// 2026-10-07 补全字段：原先整条塞进 `inner: serde_json::Value`，调用方只能
/// 手写 `["bvid"].as_str()` 之类，编译器帮不上任何忙。实测 `ranking/v2` 返回的
/// 40 个字段里，下面这些是稳定的（多次请求实测一致）。
///
/// **保留 `inner`**：B站会随时加字段（比如本轮实测就多出 `tidv2` / `tnamev2`
/// 这套 v2 分区号），而 `serde(flatten)` 到一个 `Value` 上能让调用方在不升级
/// 本 crate 的情况下先拿到新字段用。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingVideoItem {
    /// avid
    pub aid: i64,
    /// 分 P 数
    pub videos: i32,
    /// **旧**分区号（投稿的 `tid`，与 `ranking/v2` 的 `rid` 不是一套号）
    pub tid: i32,
    /// 旧分区名，如「MAD·AMV」
    pub tname: String,
    /// **新**分区号（`tidv2`，2026-10-07 实测存在）
    #[serde(default)]
    pub tidv2: Option<i64>,
    /// 新分区名（`tnamev2`）
    #[serde(default)]
    pub tnamev2: Option<String>,
    /// 封面 URL（`http://`，调用方若要 https 需自行替换）
    pub pic: String,
    /// 标题（**可能含 `<em class="keyword">` 高亮标签**，调用方渲染前要剥）
    pub title: String,
    /// 投稿时间（Unix 秒）
    pub pubdate: i64,
    /// 时长（秒）
    pub duration: i64,
    /// 分 P 的 cid
    pub cid: i64,
    /// BV 号（客户端跳转、拼链接用这个）
    pub bvid: String,
    /// UP 主
    pub owner: RankingOwner,
    /// 计数（播放 / 点赞 / 弹幕 / 收藏 / 投币 / 评论）
    pub stat: RankingStat,
    /// 是否可转载（`1` 可转载）
    #[serde(default)]
    pub copyright: i64,
    /// 全量字段兜底（见类型文档）
    #[serde(flatten)]
    pub inner: serde_json::Value,
}

/// 排行榜条目里的 UP 主。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingOwner {
    pub mid: i64,
    /// 昵称
    pub name: String,
}

/// 排行榜条目的计数。全部为整数（部分接口的热门条目会给字符串，故用
/// `serde_json::Value` 兜一层——实测本接口稳定给数字，但历史上有过字符串）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingStat {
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

/// 排行榜列表数据。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingListData {
    /// 备注信息（实测恒为 `" ranking-list 校验中"` 之类的占位，调用方别当数据用）
    pub note: String,
    /// 视频列表（实测恒 100 条）
    pub list: Vec<RankingVideoItem>,
}

#[cfg(test)]
mod tests {
    use super::super::params::VideoRankingType;
    use super::*;
    use crate::BpiClient;
    use tracing::info;

    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn test_video_ranking_list() {
        let bpi = BpiClient::new().expect("client should build");
        // 获取全站排行榜
        let resp = bpi
            .video_ranking()
            .ranking_list(VideoRankingListParams::new())
            .await;

        info!("{:?}", resp);
        assert!(resp.is_ok());

        let data = resp.unwrap();
        info!("note: {}", data.note);
        info!("排行榜视频数: {}", data.list.len());
        if let Some(first_item) = data.list.first() {
            info!(
                "first item: {}",
                serde_json::to_string_pretty(&first_item).unwrap()
            );
        }
    }

    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn test_video_ranking_list_with_rid() {
        let bpi = BpiClient::new().expect("client should build");
        // 获取日常分区排行榜 (rid=21)
        let params = VideoRankingListParams::new()
            .with_rid(21)
            .expect("rid is valid");
        let resp = bpi.video_ranking().ranking_list(params).await;

        info!("{:?}", resp);
        assert!(resp.is_ok());

        let data = resp.unwrap();
        info!("note: {}", data.note);
        info!("排行榜视频数: {}", data.list.len());
    }

    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn test_video_ranking_list_with_type() {
        let bpi = BpiClient::new().expect("client should build");
        // 获取新人排行榜
        let params = VideoRankingListParams::new().with_type(VideoRankingType::Rookie);
        let resp = bpi.video_ranking().ranking_list(params).await;

        info!("{:?}", resp);
        assert!(resp.is_ok());

        let data = resp.unwrap();
        info!("note: {}", data.note);
        info!("排行榜视频数: {}", data.list.len());
    }

    // --- 非网络测试：分区号表的自洽性 ---

    /// rid 与名字各自唯一：任一重复都会让调用方渲染出重复项 / 重复 key。
    #[test]
    fn zones_are_unique() {
        let mut rids: Vec<u32> = ZONES.iter().map(|z| z.rid).collect();
        rids.sort_unstable();
        let before = rids.len();
        rids.dedup();
        assert_eq!(before, rids.len(), "分区 rid 有重复");

        let mut names: Vec<&str> = ZONES.iter().map(|z| z.name).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(before, names.len(), "分区名有重复");
    }

    /// 分区号必须落在 1000~1999（B站新版号段）。
    ///
    /// 这条是**防误用旧号**的回归线：旧投稿 tid（1/3/4/13/23/36…）也在
    /// `ranking/v2` 的 `rid` 参数位上，写错时接口不报参数错，而是返回别的
    /// 分区的内容或直接 -404 —— 靠报错是发现不了的，只能靠这里拦住。
    #[test]
    fn zone_rids_are_in_the_new_number_range() {
        for z in ZONES {
            assert!(
                (1000..2000).contains(&z.rid),
                "分区「{}」的 rid={} 不在新版号段（1000~1999）—— \
                 是不是误用了投稿的旧 tid？",
                z.name,
                z.rid
            );
        }
    }

    /// `RankingZone::name_of` 的兜底：未知 rid 返回占位名而不是 panic。
    #[test]
    fn zone_name_falls_back_for_unknown_rid() {
        assert_eq!(RankingZone::name_of(1005), "动画");
        assert_eq!(RankingZone::name_of(0), "分区");
        assert_eq!(RankingZone::name_of(999999), "分区");
    }
}
