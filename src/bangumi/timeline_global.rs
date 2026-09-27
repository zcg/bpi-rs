//! 全站周番更新时间表（`bangumi.bilibili.com/web_api/timeline_global`）。
//!
//! 与 [`crate::bangumi::BangumiTimelineParams`] 走的 `api.bilibili.com/pgc/web/timeline`
//! 不是同一个接口：后者按分类/年份取时间表，本接口一次给出**全站近几周**的每日
//! 更新表（含 `is_today`），且 host 是 `bangumi.bilibili.com`（无 envelope 包装，
//! 直接是数组）。
//!
//! 字段取自 2026-09-27 匿名实测响应。

use serde::{Deserialize, Serialize};

use crate::bangumi::BangumiClient;
use crate::{BilibiliRequest, BpiResult};

const TIMELINE_GLOBAL_ENDPOINT: &str = "https://bangumi.bilibili.com/web_api/timeline_global";

/// 某一天更新的番剧条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiTimelineGlobalSeason {
    /// 番剧 id（season_id）。
    #[serde(default)]
    pub season_id: i64,
    /// 剧集 id（ep_id）。
    #[serde(default)]
    pub ep_id: i64,
    /// 番剧标题。
    #[serde(default)]
    pub title: String,
    /// 更新集数（实测为字符串，如 `"第3话"`）。
    #[serde(default)]
    pub pub_index: String,
    /// 更新时间文案。
    #[serde(default)]
    pub pub_time: String,
    /// 更新时间戳（秒）。
    #[serde(default)]
    pub pub_ts: i64,
    /// 是否已更新（实测为 int 0/1）。
    #[serde(default)]
    pub is_published: i64,
    /// 延播标记。
    #[serde(default)]
    pub delay: i64,
    /// 追番人数。
    #[serde(default)]
    pub follow: i64,
    /// 收藏人数。
    #[serde(default)]
    pub favorites: i64,
    /// 番剧状态。
    #[serde(default)]
    pub season_status: i64,
    /// 竖版封面。
    #[serde(default)]
    pub cover: String,
    /// 横版封面。
    #[serde(default)]
    pub square_cover: String,
    /// 播放页链接。
    #[serde(default)]
    pub url: String,
}

/// 某一天的更新表。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BangumiTimelineGlobalDay {
    /// 日期文案（实测形如 `"9-21"`）。
    #[serde(default)]
    pub date: String,
    /// 日期零点时间戳。
    #[serde(default)]
    pub date_ts: i64,
    /// 星期几（1 = 周一）。
    #[serde(default)]
    pub day_of_week: i64,
    /// 是否今天（实测为 int 0/1）。
    #[serde(default)]
    pub is_today: i64,
    /// 当天更新的番剧。
    #[serde(default)]
    pub seasons: Vec<BangumiTimelineGlobalSeason>,
}

impl BangumiClient<'_> {
    /// 全站周番更新时间表（按天分组）。
    ///
    /// ⚠️ 该 host 不走 `{"code":…,"data":…}` envelope，`data` 直接是数组。
    pub async fn timeline_global(&self) -> BpiResult<Vec<BangumiTimelineGlobalDay>> {
        self.client
            .get(TIMELINE_GLOBAL_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("bangumi.timeline_global")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const TIMELINE_BODY: &str = r#"{"code":0,"message":"0","data":[{"date":"9-21","date_ts":1789920000,"day_of_week":1,"is_today":0,"seasons":[{"cover":"https://i0.hdslb.com/c.jpg","delay":0,"ep_id":1,"favorites":10,"follow":20,"is_published":1,"pub_index":"第3话","pub_time":"12:00","pub_ts":1789920000,"season_id":2,"season_status":1,"square_cover":"https://i0.hdslb.com/s.jpg","title":"x","url":"https://www.bilibili.com/bangumi/play/ss2"}]}]}"#;

    /// `data` 是数组；按对象建模会解不出来。
    #[test]
    fn timeline_global_decodes_array_payload() -> BpiResult<()> {
        let payload =
            ApiEnvelope::<Vec<BangumiTimelineGlobalDay>>::from_slice(TIMELINE_BODY.as_bytes())?
                .into_payload()?;

        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0].date, "9-21");
        assert_eq!(payload[0].seasons[0].pub_index, "第3话");
        assert_eq!(payload[0].seasons[0].season_id, 2);
        Ok(())
    }

    /// 没有番剧的日子 `seasons` 为空数组，不应解码失败。
    #[test]
    fn timeline_global_tolerates_empty_day() -> BpiResult<()> {
        let body = r#"{"code":0,"message":"0","data":[{"date":"9-22","date_ts":1,"day_of_week":2,"is_today":1,"seasons":[]}]}"#;
        let payload = ApiEnvelope::<Vec<BangumiTimelineGlobalDay>>::from_slice(body.as_bytes())?
            .into_payload()?;

        assert!(payload[0].seasons.is_empty());
        assert_eq!(payload[0].is_today, 1);
        Ok(())
    }
}
