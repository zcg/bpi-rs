//! 视频排行
//!
//! # ⚠️ 端点存活状态（2026-10-07 用真实登录态逐个实测，非文档推断）
//!
//! | 端点 | 常量 | 实测结果 |
//! |---|---|---|
//! | `x/web-interface/ranking/v2` | [`RANKING_LIST_ENDPOINT`] | ✅ **可用**，匿名 `code=0` / 100 条，无需 WBI 签名。**分区浏览用这个** |
//! | `x/web-interface/popular` | [`POPULAR_LIST_ENDPOINT`] | ✅ 可用 |
//! | `x/web-interface/newlist` | [`REGION_NEWLIST_ENDPOINT`] | ❌ **不能按分区取内容**（详见下） |
//! | `x/web-interface/dynamic/region` | [`REGION_DYNAMIC_ENDPOINT`] | ❌ **-404 已下线**（带 Cookie 也一样） |
//! | `x/web-interface/dynamic/tag` | [`REGION_TAG_DYNAMIC_ENDPOINT`] | 疑似随上一条一起下线（未单独实测） |
//! | `x/web-interface/newlist_rank` | [`REGION_NEWLIST_RANK_ENDPOINT`] | ⚠️ `code=0` 但 `data.result` 恒 `null`，登录态也不行 |
//! | `x/web-interface/popular/series/one` | [`POPULAR_SERIES_ONE_ENDPOINT`] | ⚠️ `-352`（风控拒绝，未登录态必现） |
//!
//! ## `newlist` 为什么不能用来做分区浏览
//!
//! 社区文档（bilibili-API-collect）对它的评价是"**在 Web 端实际情况中被请求，
//! 但似乎未在页面中显示，作用尚不清楚**"——它本来就不是分区浏览接口。
//! 2026-10-07 实测确认它已彻底不按 `rid` 过滤：
//!
//! - `rid=0`（全部分区）：正常，`page.count` ≈ 636 万；
//! - `rid=1`（动画）：返回的 `tname` 是「特摄 / 综合 / 同人·手书」——**别的分区的
//!   二级分区**，且 `page.count` 恒为 `0`；
//! - `rid>=217`：`archives` 直接是空数组。
//!
//! **仍在库里的理由**：`rid=0` 那条路还能用，且它没有更好的替代；调用方请自行
//! 确认 `data.page.count > 0`，否则说明这个 `rid` 已经取不到内容。
//!
//! ## `ranking/v2` 的 rid 是新版分区号，与投稿的 tid 不是一套
//!
//! 实测可用的 14 个 rid 见 [`ranking::ZONES`]（1001 影视 / 1005 动画 / …）。
//! 旧 rid（0/1/3/4/13/23/36/…）在这条链上**大多 -404**。

pub(crate) const POPULAR_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/popular";
pub(crate) const POPULAR_SERIES_LIST_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/popular/series/list";
/// ⚠️ 实测 `-352`（风控），未登录态必现。见模块头存活表。
pub(crate) const POPULAR_SERIES_ONE_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/popular/series/one";
pub(crate) const POPULAR_PRECIOUS_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/popular/precious";
/// ✅ 2026-10-07 实测可用：匿名 `code=0` / 100 条，**无需 WBI 签名**。
/// 分区浏览（首页「分区」页）就走这条。rid 用新版号，见 [`ranking::ZONES`]。
pub(crate) const RANKING_LIST_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/ranking/v2";
/// ❌ **已下线**：2026-10-07 实测 `-404`（带 Cookie 亦然）。保留常量仅为让
/// 编译期继续提示"这个端点没了"，任何新代码都别再用 [`super::client::
/// VideoRankingClient::region_dynamic`]。
pub(crate) const REGION_DYNAMIC_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/dynamic/region";
/// ❌ **不能按分区取内容**（`rid` 被忽略、`page.count` 恒 0）。见模块头。
/// `rid=0` 尚可用。分区浏览改用 [`RANKING_LIST_ENDPOINT`]。
pub(crate) const REGION_NEWLIST_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/newlist";
/// ⚠️ 实测 `code=0` 但 `data.result` 恒 `null`（带 Cookie 也一样）。
/// 见模块头存活表。
pub(crate) const REGION_NEWLIST_RANK_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/newlist_rank";
/// 疑似随 [`REGION_DYNAMIC_ENDPOINT`] 一起下线（未单独实测，留待验证）。
pub(crate) const REGION_TAG_DYNAMIC_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/dynamic/tag";

pub mod client;
pub mod dynamic;
pub mod params;
pub mod popular;
pub mod precious_videos;
pub mod ranking;

pub use client::VideoRankingClient;

pub use params::{
    PopularSeriesOneParams, VideoNewListRankOrder, VideoPopularListParams, VideoRankingListParams,
    VideoRankingType, VideoRegionDynamicParams, VideoRegionNewListParams,
    VideoRegionNewListRankParams, VideoRegionTagDynamicParams,
};

/// 分区号表与排行榜条目类型。调用方一般只需要 `ZONES` / `RankingListData`。
pub use ranking::{
    RankingListData, RankingOwner, RankingStat, RankingVideoItem, RankingZone, ZONES,
};

/// 热门流条目类型。**与上面的 `ranking` 分开**：`popular` 与
/// `ranking/v2` 是两个独立端点，B站可以只改其中一个的字段。
pub use popular::{PopularItem, PopularOwner, PopularStat};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::probe::contract::HttpMethod;
    use crate::probe::endpoint_contract::EndpointContract;
    use crate::{ApiEnvelope, BpiError, BpiResult};

    use super::dynamic::{NewListRankData, RegionArchivesData};
    use super::popular::{PopularListData, PopularSeriesListData, PopularSeriesOneData};
    use super::precious_videos::PreciousVideoData;
    use super::ranking::RankingListData;

    const PROFILES: [&str; 3] = ["anonymous", "normal", "vip"];

    fn contract(endpoint: &str) -> BpiResult<EndpointContract> {
        let path = format!("tests/contracts/video_ranking/read/{endpoint}/contract.json");
        let bytes = std::fs::read(&path)
            .map_err(|err| BpiError::parse(format!("failed to read {path}: {err}")))?;
        EndpointContract::from_slice(&bytes)
    }

    fn fixture(endpoint: &str, profile: &str, suffix: &str) -> BpiResult<Vec<u8>> {
        let path = format!(
            "tests/contracts/video_ranking/read/{endpoint}/responses/{profile}.{suffix}.json"
        );
        std::fs::read(&path).map_err(|err| BpiError::parse(format!("failed to read {path}: {err}")))
    }

    fn local_probe_body(endpoint: &str, profile: &str) -> Option<serde_json::Value> {
        let path =
            format!("target/bpi-probe-runs/video_ranking/read/{endpoint}/{profile}.response.json");
        let bytes = std::fs::read(path).ok()?;
        let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
        value
            .get("response")
            .and_then(|response| response.get("body"))
            .cloned()
    }

    #[test]
    fn video_ranking_read_contracts_match_endpoint_requests() -> BpiResult<()> {
        let expectations = [
            (
                "popular-list",
                "video_ranking.popular_list",
                POPULAR_LIST_ENDPOINT,
                VideoPopularListParams::new()
                    .with_page(1)?
                    .with_page_size(2)?
                    .query_pairs(),
                Some("PopularListData"),
                false,
                Some(0),
            ),
            (
                "popular-series-list",
                "video_ranking.popular_series_list",
                POPULAR_SERIES_LIST_ENDPOINT,
                Vec::new(),
                Some("PopularSeriesListData"),
                false,
                Some(0),
            ),
            (
                "popular-series-one",
                "video_ranking.popular_series_one",
                POPULAR_SERIES_ONE_ENDPOINT,
                PopularSeriesOneParams::new(1)?.query_pairs(),
                Some("PopularSeriesOneData"),
                true,
                Some(0),
            ),
            (
                "popular-precious",
                "video_ranking.popular_precious",
                POPULAR_PRECIOUS_ENDPOINT,
                Vec::new(),
                Some("PreciousVideoData"),
                false,
                Some(0),
            ),
            (
                "ranking-list",
                "video_ranking.ranking_list",
                RANKING_LIST_ENDPOINT,
                VideoRankingListParams::new()
                    .with_rid(1)?
                    .with_type(VideoRankingType::All)
                    .query_pairs(),
                Some("RankingListData"),
                false,
                Some(0),
            ),
            (
                "region-dynamic",
                "video_ranking.region_dynamic",
                REGION_DYNAMIC_ENDPOINT,
                VideoRegionDynamicParams::new(21)?
                    .with_page(1)?
                    .with_page_size(2)?
                    .query_pairs(),
                None,
                false,
                Some(-404),
            ),
            (
                "region-tag-dynamic",
                "video_ranking.region_tag_dynamic",
                REGION_TAG_DYNAMIC_ENDPOINT,
                VideoRegionTagDynamicParams::new(136, 10026108)?
                    .with_page(1)?
                    .with_page_size(2)?
                    .query_pairs(),
                Some("RegionArchivesData"),
                false,
                Some(0),
            ),
            (
                "region-newlist",
                "video_ranking.region_newlist",
                REGION_NEWLIST_ENDPOINT,
                VideoRegionNewListParams::new(231)?
                    .with_page(1)?
                    .with_page_size(2)?
                    .with_type(1)?
                    .query_pairs(),
                Some("RegionArchivesData"),
                false,
                Some(0),
            ),
            (
                "region-newlist-rank",
                "video_ranking.region_newlist_rank",
                REGION_NEWLIST_RANK_ENDPOINT,
                VideoRegionNewListRankParams::new(231, 2, "20260701", "20260703")?
                    .with_order(VideoNewListRankOrder::Click)
                    .with_page(1)?
                    .query_pairs(),
                Some("NewListRankData"),
                false,
                Some(0),
            ),
        ];

        for (endpoint, name, url, query_pairs, rust_model, requires_wbi, api_code) in expectations {
            let contract = contract(endpoint)?;

            assert_eq!(contract.name, name);
            assert_eq!(contract.request.method, HttpMethod::Get);
            assert_eq!(contract.request.url.as_str(), url);
            assert_eq!(contract.request.auth.requires_wbi(), requires_wbi);
            assert_eq!(contract.cases.len(), 3);

            for (key, value) in query_pairs {
                assert_eq!(
                    contract.request.query.get(key).map(String::as_str),
                    Some(value.as_str())
                );
            }

            for case in &contract.cases {
                assert_eq!(case.response.http_status, Some(200));
                assert_eq!(case.response.api_code, api_code);
                assert_eq!(case.response.rust_model.as_deref(), rust_model);
                assert_eq!(case.auth.requires_wbi(), requires_wbi);
                if case.name == "anonymous" {
                    assert!(!case.auth.requires_cookie());
                } else {
                    assert!(case.auth.requires_cookie());
                }
            }
        }

        Ok(())
    }

    #[test]
    fn video_ranking_read_response_fixtures_parse_declared_models() -> BpiResult<()> {
        for profile in PROFILES {
            let popular = ApiEnvelope::<PopularListData>::from_slice(&fixture(
                "popular-list",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert!(popular.list.len() <= 2);

            let series_list = ApiEnvelope::<PopularSeriesListData>::from_slice(&fixture(
                "popular-series-list",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert!(!series_list.list.is_empty());

            let series_one = ApiEnvelope::<PopularSeriesOneData>::from_slice(&fixture(
                "popular-series-one",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert_eq!(series_one.config.number, 1);

            let precious = ApiEnvelope::<PreciousVideoData>::from_slice(&fixture(
                "popular-precious",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert!(!precious.list.is_empty());

            let ranking = ApiEnvelope::<RankingListData>::from_slice(&fixture(
                "ranking-list",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert!(!ranking.note.is_empty());
            assert!(ranking.list.len() <= 2);

            let region_dynamic = ApiEnvelope::<RegionArchivesData>::from_slice(&fixture(
                "region-dynamic",
                profile,
                "error",
            )?)?;
            assert_eq!(
                region_dynamic.ensure_success().unwrap_err().code(),
                Some(-404)
            );

            let tag_dynamic = ApiEnvelope::<RegionArchivesData>::from_slice(&fixture(
                "region-tag-dynamic",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert_eq!(tag_dynamic.page.size, 2);

            let newlist = ApiEnvelope::<RegionArchivesData>::from_slice(&fixture(
                "region-newlist",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert_eq!(newlist.page.size, 2);

            let newlist_rank = ApiEnvelope::<NewListRankData>::from_slice(&fixture(
                "region-newlist-rank",
                profile,
                "success",
            )?)?
            .into_payload()?;
            assert_eq!(newlist_rank.pagesize, 2);
        }

        Ok(())
    }

    #[test]
    fn video_ranking_read_models_match_local_probe_outputs_when_available() -> BpiResult<()> {
        for profile in PROFILES {
            if let Some(body) = local_probe_body("popular-list", profile) {
                let payload =
                    serde_json::from_value::<ApiEnvelope<PopularListData>>(body)?.into_payload()?;
                assert!(!payload.list.is_empty());
            }

            if let Some(body) = local_probe_body("popular-series-list", profile) {
                let payload = serde_json::from_value::<ApiEnvelope<PopularSeriesListData>>(body)?
                    .into_payload()?;
                assert!(!payload.list.is_empty());
            }

            if let Some(body) = local_probe_body("popular-series-one", profile) {
                let payload = serde_json::from_value::<ApiEnvelope<PopularSeriesOneData>>(body)?
                    .into_payload()?;
                assert_eq!(payload.config.number, 1);
            }

            if let Some(body) = local_probe_body("popular-precious", profile) {
                let payload = serde_json::from_value::<ApiEnvelope<PreciousVideoData>>(body)?
                    .into_payload()?;
                assert!(!payload.list.is_empty());
            }

            if let Some(body) = local_probe_body("ranking-list", profile) {
                let payload =
                    serde_json::from_value::<ApiEnvelope<RankingListData>>(body)?.into_payload()?;
                assert!(!payload.list.is_empty());
            }

            if let Some(body) = local_probe_body("region-dynamic", profile) {
                let envelope = serde_json::from_value::<ApiEnvelope<RegionArchivesData>>(body)?;
                assert_eq!(envelope.ensure_success().unwrap_err().code(), Some(-404));
            }

            for endpoint in ["region-tag-dynamic", "region-newlist"] {
                if let Some(body) = local_probe_body(endpoint, profile) {
                    let payload = serde_json::from_value::<ApiEnvelope<RegionArchivesData>>(body)?
                        .into_payload()?;
                    assert_eq!(payload.page.size, 2);
                }
            }

            if let Some(body) = local_probe_body("region-newlist-rank", profile) {
                let payload =
                    serde_json::from_value::<ApiEnvelope<NewListRankData>>(body)?.into_payload()?;
                assert_eq!(payload.pagesize, 2);
            }
        }

        Ok(())
    }
}
