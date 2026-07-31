//! SponsorBlock 客户端
//!
//! 接口与参数对齐官方文档：
//! <https://github.com/hanydd/BilibiliSponsorBlock/wiki/API>

use reqwest::RequestBuilder;

use crate::sponsorblock::DEFAULT_SERVER;
use crate::sponsorblock::model::{
    PortVideo, PostPortVideoRequest, PostSkipSegmentsRequest, SegmentItem, SponsorBlockVote,
    UserInfo, UserInfoValues,
};
use crate::{BilibiliRequest, BpiClient, BpiError, BpiResult};

/// SponsorBlock API 客户端。
///
/// 该客户端独立于 B 站 API：不使用 B 站请求头与 cookie，所有接口无需登录。
/// 默认服务端地址为 `https://www.bsbsb.top`，可通过
/// [`SponsorBlockClient::with_server`] 自定义。
#[derive(Clone, Copy)]
pub struct SponsorBlockClient<'a> {
    client: &'a BpiClient,
    server: &'static str,
    origin: Option<&'static str>,
    ext_version: Option<&'static str>,
    skip_cache: bool,
}

impl<'a> SponsorBlockClient<'a> {
    /// 使用默认服务端地址创建客户端。
    pub fn new(client: &'a BpiClient) -> Self {
        Self {
            client,
            server: DEFAULT_SERVER,
            origin: None,
            ext_version: None,
            skip_cache: false,
        }
    }

    /// 自定义服务端基地址。
    pub fn with_server(mut self, server: &'static str) -> Self {
        self.server = server.trim_end_matches('/');
        self
    }

    /// 附加 `origin` 请求头（官方要求，标识调用来源）。
    pub fn with_origin(mut self, origin: &'static str) -> Self {
        self.origin = Some(origin);
        self
    }

    /// 附加 `x-ext-version` 请求头（官方要求，标识版本号）。
    pub fn with_ext_version(mut self, ext_version: &'static str) -> Self {
        self.ext_version = Some(ext_version);
        self
    }

    /// 附加 `x-skip-cache: 1` 强制刷新 nginx 缓存。
    ///
    /// 官方建议在提交操作后调用一次以获取最新数据；请谨慎使用，
    /// 过于频繁会增大服务器压力。
    pub fn with_skip_cache(mut self, skip_cache: bool) -> Self {
        self.skip_cache = skip_cache;
        self
    }

    fn apply_headers(&self, builder: RequestBuilder) -> RequestBuilder {
        let mut builder = builder.with_user_agent();
        if let Some(origin) = self.origin {
            builder = builder.header("origin", origin);
        }
        if let Some(ext_version) = self.ext_version {
            builder = builder.header("x-ext-version", ext_version);
        }
        if self.skip_cache {
            // 与官方插件 callAPI 的实现一致：X-SKIP-CACHE + cache-control
            builder = builder.header("x-skip-cache", "1");
            builder = builder.header("cache-control", "no-cache");
        }
        builder
    }

    /// 获取视频跳过片段（`GET /api/skipSegments`）。
    ///
    /// `video_id` 是视频 BVID；`cid` 可选，不提供时返回所有分 P 的片段。
    /// 默认返回除 `filler` 之外的所有类别。
    pub async fn get_skip_segments(
        &self,
        video_id: &str,
        cid: Option<u64>,
    ) -> BpiResult<Vec<SegmentItem>> {
        if video_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "videoID",
                "video id must not be empty",
            ));
        }

        let mut pairs = vec![("videoID", video_id.to_string())];
        if let Some(cid) = cid {
            pairs.push(("cid", cid.to_string()));
        }

        let bytes = self
            .apply_headers(
                self.client
                    .get(&format!("{}/api/skipSegments", self.server)),
            )
            .query(&pairs)
            .send_request("sponsorblock.get_skip_segments")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 通过 BVID 哈希前缀获取片段（`GET /api/skipSegments/:sha256HashPrefix`）。
    ///
    /// `sha256_hash_prefix` 是 BVID 的 SHA-256 哈希前 4-32 个字符（建议 4），
    /// 提供隐私保护，服务器无法得知具体视频。
    pub async fn get_skip_segments_by_hash(
        &self,
        sha256_hash_prefix: &str,
    ) -> BpiResult<Vec<serde_json::Value>> {
        if sha256_hash_prefix.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "sha256HashPrefix",
                "prefix must not be empty",
            ));
        }

        let bytes = self
            .apply_headers(self.client.get(&format!(
                "{}/api/skipSegments/{}",
                self.server, sha256_hash_prefix
            )))
            .send_request("sponsorblock.get_skip_segments_by_hash")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 提交跳过片段（`POST /api/skipSegments`）。
    pub async fn post_skip_segments(
        &self,
        request: &PostSkipSegmentsRequest,
    ) -> BpiResult<Vec<SegmentItem>> {
        let bytes = self
            .apply_headers(
                self.client
                    .post(&format!("{}/api/skipSegments", self.server)),
            )
            .json(request)
            .send_request("sponsorblock.post_skip_segments")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 对片段投票（`POST /api/voteOnSponsorTime`）。
    ///
    /// 常规投票与修改类别二选一（见 [`SponsorBlockVote`]）。
    /// 参数置于 query string，与官方插件 `voteRequest.ts` 的实现一致。
    pub async fn vote_on_sponsor_time(&self, vote: &SponsorBlockVote) -> BpiResult<()> {
        if vote.vote_type.is_none() && vote.category.is_none() {
            return Err(BpiError::invalid_parameter(
                "vote",
                "vote_type and category are mutually exclusive, one is required",
            ));
        }

        self.apply_headers(
            self.client
                .post(&format!("{}/api/voteOnSponsorTime", self.server)),
        )
        .query(&vote.query_pairs())
        .send_request("sponsorblock.vote_on_sponsor_time")
        .await?;

        Ok(())
    }

    /// 记录跳过片段（`POST /api/viewedVideoSponsorTime`）。
    pub async fn viewed_video_sponsor_time(&self, uuid: &str) -> BpiResult<()> {
        if uuid.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "UUID",
                "uuid must not be empty",
            ));
        }

        self.apply_headers(
            self.client
                .post(&format!("{}/api/viewedVideoSponsorTime", self.server)),
        )
        .json(&serde_json::json!({ "UUID": uuid }))
        .send_request("sponsorblock.viewed_video_sponsor_time")
        .await?;

        Ok(())
    }

    /// 获取片段详细信息（`GET /api/segmentInfo`，最多一次查询 10 个）。
    pub async fn segment_info(&self, uuids: &[String]) -> BpiResult<Vec<serde_json::Value>> {
        if uuids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "UUIDs",
                "at least one uuid is required",
            ));
        }

        let bytes = self
            .apply_headers(self.client.get(&format!("{}/api/segmentInfo", self.server)))
            .query(&[("UUIDs", uuids.join(","))])
            .send_request("sponsorblock.segment_info")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 检测服务可用性（`GET /api/status/:value`），返回服务运行时长文本。
    pub async fn status(&self, value: &str) -> BpiResult<String> {
        if value.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "value",
                "value must not be empty",
            ));
        }

        let bytes = self
            .apply_headers(
                self.client
                    .get(&format!("{}/api/status/{}", self.server, value)),
            )
            .send_request("sponsorblock.status")
            .await?;

        let text = String::from_utf8_lossy(&bytes).trim().to_string();
        if text.is_empty() || !text.chars().all(|ch| ch.is_ascii_digit() || ch == '.') {
            return Err(BpiError::parse("status 响应不是数字字符串"));
        }

        Ok(text)
    }

    /// 检测服务可用性（`GET /api/status/uptime`）。
    pub async fn uptime_status(&self) -> BpiResult<String> {
        self.status("uptime").await
    }

    /// 查询用户统计信息（`GET /api/userInfo`）。
    ///
    /// `values` 指定要查询的字段列表；不传时使用官方默认字段集。
    pub async fn user_info(
        &self,
        user_id: &str,
        values: impl IntoIterator<Item = UserInfoValues>,
    ) -> BpiResult<UserInfo> {
        if user_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "userID",
                "user id must not be empty",
            ));
        }

        let values_json = serde_json::to_string(
            &values
                .into_iter()
                .map(UserInfoValues::as_value)
                .collect::<Vec<_>>(),
        )
        .map_err(|_| BpiError::parse("values 序列化失败"))?;

        let bytes = self
            .apply_headers(self.client.get(&format!("{}/api/userInfo", self.server)))
            .query(&[("userID", user_id.to_string()), ("values", values_json)])
            .send_request("sponsorblock.user_info")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 查询空降参考（`GET /api/portVideo`），返回 B 站-YouTube 视频绑定记录。
    pub async fn get_port_video(&self, video_id: &str, cid: u64) -> BpiResult<PortVideo> {
        if video_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "videoID",
                "video id must not be empty",
            ));
        }

        let bytes = self
            .apply_headers(self.client.get(&format!("{}/api/portVideo", self.server)))
            .query(&[("videoID", video_id.to_string()), ("cid", cid.to_string())])
            .send_request("sponsorblock.get_port_video")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 提交视频绑定（`POST /api/portVideo`），返回绑定记录 UUID。
    pub async fn post_port_video(&self, request: &PostPortVideoRequest) -> BpiResult<String> {
        let value: serde_json::Value = {
            let bytes = self
                .apply_headers(self.client.post(&format!("{}/api/portVideo", self.server)))
                .json(request)
                .send_request("sponsorblock.post_port_video")
                .await?;

            serde_json::from_slice(&bytes).map_err(BpiError::from)?
        };

        value
            .get("UUID")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| BpiError::parse("UUID 缺失"))
    }
}

impl BpiClient {
    /// 创建 SponsorBlock 第三方客户端。
    #[cfg(feature = "sponsorblock")]
    pub fn sponsorblock(&self) -> SponsorBlockClient<'_> {
        SponsorBlockClient::new(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sponsorblock::model::{ActionType, SegmentType};

    fn client() -> BpiClient {
        BpiClient::new().expect("client builds")
    }

    #[test]
    fn new_defaults_to_bsbsb_top() {
        let bpi = client();
        let sponsor = SponsorBlockClient::new(&bpi);

        assert_eq!(sponsor.server, "https://www.bsbsb.top");
    }

    #[test]
    fn with_server_trims_trailing_slash() {
        let bpi = client();
        let sponsor = SponsorBlockClient::new(&bpi).with_server("https://example.invalid/");

        assert_eq!(sponsor.server, "https://example.invalid");
    }

    #[test]
    fn vote_constructors_cover_both_modes() {
        let by_type = SponsorBlockVote::by_type("uuid", 1, "uid");
        assert!(by_type.vote_type.is_some());
        assert!(by_type.category.is_none());

        let by_category = SponsorBlockVote::by_category("uuid", SegmentType::Intro, "uid");
        assert!(by_category.category.is_some());
        assert!(by_category.vote_type.is_none());
    }

    #[test]
    fn vote_query_pairs_carry_uuid_and_user() {
        let vote = SponsorBlockVote::by_type("uuid-1", 1, "uid-1");
        let pairs = vote.query_pairs();

        assert!(pairs.contains(&("UUID", "uuid-1".to_string())));
        assert!(pairs.contains(&("userID", "uid-1".to_string())));
        assert!(pairs.contains(&("type", "1".to_string())));
    }

    #[test]
    fn vote_category_query_uses_official_name() {
        let vote = SponsorBlockVote::by_category("uuid", SegmentType::MusicOfftopic, "uid");
        let pairs = vote.query_pairs();

        assert!(pairs.contains(&("category", "music_offtopic".to_string())));
    }

    #[test]
    fn segment_types_serialize_official_names() -> BpiResult<()> {
        assert_eq!(
            serde_json::to_string(&SegmentType::MusicOfftopic)?,
            "\"music_offtopic\""
        );
        assert_eq!(
            serde_json::to_string(&SegmentType::PoiHighlight)?,
            "\"poi_highlight\""
        );
        assert_eq!(
            serde_json::to_string(&SegmentType::ExclusiveAccess)?,
            "\"exclusive_access\""
        );
        assert_eq!(serde_json::to_string(&ActionType::Poi)?, "\"poi\"");
        Ok(())
    }

    #[test]
    fn sponsorblock_endpoints_match_documented_paths() {
        let bpi = client();
        let sponsor = SponsorBlockClient::new(&bpi);

        assert_eq!(
            format!("{}/api/skipSegments", sponsor.server),
            "https://www.bsbsb.top/api/skipSegments"
        );
        assert_eq!(
            format!("{}/api/status/uptime", sponsor.server),
            "https://www.bsbsb.top/api/status/uptime"
        );
        assert_eq!(
            format!("{}/api/userInfo", sponsor.server),
            "https://www.bsbsb.top/api/userInfo"
        );
        assert_eq!(
            format!("{}/api/portVideo", sponsor.server),
            "https://www.bsbsb.top/api/portVideo"
        );
        assert_eq!(
            format!("{}/api/segmentInfo", sponsor.server),
            "https://www.bsbsb.top/api/segmentInfo"
        );
    }

    #[test]
    fn segment_item_decodes_from_json() -> BpiResult<()> {
        let items: Vec<SegmentItem> = serde_json::from_slice(
            br#"[{"segment":[10.5,20.0],"cid":"123","UUID":"abc","category":"sponsor","actionType":"skip","locked":0,"votes":2,"videoDuration":300}]"#,
        )?;

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].category, "sponsor");
        assert_eq!(items[0].segment, [10.5, 20.0]);
        assert_eq!(items[0].cid, "123");
        assert_eq!(items[0].votes, 2);
        Ok(())
    }

    #[test]
    fn user_info_decodes_statistics() -> BpiResult<()> {
        let info: UserInfo = serde_json::from_slice(
            br#"{"userID":"pub","userName":"name","viewCount":42,"minutesSaved":123.5,"segmentCount":7,"ignoredSegmentCount":1,"ignoredViewCount":2,"reputation":1.5,"vip":1}"#,
        )?;

        assert_eq!(info.view_count, 42);
        assert_eq!(info.minutes_saved, 123.5);
        assert_eq!(info.segment_count, 7);
        assert_eq!(info.vip, 1);
        Ok(())
    }

    #[test]
    fn all_category_names_match_official_list() {
        assert!(SegmentType::ALL.contains(&"music_offtopic"));
        assert!(SegmentType::ALL.contains(&"poi_highlight"));
        assert!(SegmentType::ALL.contains(&"exclusive_access"));
        assert!(ActionType::ALL.contains(&"poi"));
        assert!(ActionType::ALL.contains(&"chapter"));
    }
}
