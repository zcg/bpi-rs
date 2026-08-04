//! 综合搜索与热搜榜接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/search)

use serde::{Deserialize, Serialize};

use crate::search::client::SearchClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SEARCH_ALL_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/wbi/search/all/v2";
const SEARCH_SQUARE_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/search/square";
const TRENDING_RANKING_ENDPOINT: &str = "https://app.bilibili.com/x/v2/search/trending/ranking";
const SEARCH_RECOMMEND_ENDPOINT: &str = "https://app.bilibili.com/x/v2/search/recommend";
const TOPIC_PUB_SEARCH_ENDPOINT: &str = "https://app.bilibili.com/x/topic/pub/search";

/// 综合搜索返回的分组结果。
///
/// 综合搜索会在一次响应里返回视频、用户、番剧等多种异构结果，
/// 因此每组的条目保留为原始 JSON，由调用方按 [`Self::result_type`] 自行解析。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchAllGroup {
    /// 结果类型，例如 `video`、`bili_user`、`media_bangumi`。
    pub result_type: String,
    /// 该类型下的原始条目列表。
    #[serde(default)]
    pub data: Vec<serde_json::Value>,
}

impl SearchAllGroup {
    /// 将该组条目解析为指定类型。
    ///
    /// # Errors
    ///
    /// 任意条目与 `T` 的结构不匹配时返回 [`BpiError::Decode`]。
    pub fn parse<T>(&self) -> BpiResult<Vec<T>>
    where
        T: serde::de::DeserializeOwned,
    {
        self.data
            .iter()
            .map(|item| serde_json::from_value(item.clone()).map_err(BpiError::from))
            .collect()
    }
}

/// `/x/web-interface/wbi/search/all/v2` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchAllData {
    /// 本次搜索的会话 ID。
    #[serde(default)]
    pub seid: String,
    /// 当前页码。
    #[serde(default)]
    pub page: u32,
    /// 每页条数。
    #[serde(default)]
    pub pagesize: u32,
    /// 结果总条数。
    #[serde(default, rename = "numResults")]
    pub num_results: u64,
    /// 结果总页数。
    #[serde(default, rename = "numPages")]
    pub num_pages: u64,
    /// 搜索纠错建议词。
    #[serde(default)]
    pub suggest_keyword: String,
    /// 按类型分组的搜索结果。
    #[serde(default)]
    pub result: Vec<SearchAllGroup>,
}

impl SearchAllData {
    /// 按结果类型查找分组。
    pub fn group(&self, result_type: &str) -> Option<&SearchAllGroup> {
        self.result
            .iter()
            .find(|group| group.result_type == result_type)
    }
}

/// 热搜条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchTrendingItem {
    /// 搜索关键词。
    #[serde(default)]
    pub keyword: String,
    /// 展示文字。
    #[serde(default)]
    pub show_name: String,
    /// 图标 URL。
    #[serde(default)]
    pub icon: String,
    /// 跳转地址。
    #[serde(default)]
    pub uri: String,
    /// 跳转类型。
    #[serde(default)]
    pub goto: String,
}

/// `/x/web-interface/search/square` 中的热搜榜。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchTrending {
    /// 榜单标题。
    #[serde(default)]
    pub title: String,
    /// 跟踪 ID。
    #[serde(default)]
    pub trackid: String,
    /// 热搜条目列表。
    #[serde(default)]
    pub list: Vec<SearchTrendingItem>,
}

/// `/x/web-interface/search/square` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSquareData {
    /// 热搜榜。
    #[serde(default)]
    pub trending: Option<SearchTrending>,
}

/// APP 端热搜条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchTrendingRankingItem {
    /// 名次。
    #[serde(default)]
    pub position: u32,
    /// 搜索关键词。
    #[serde(default)]
    pub keyword: String,
    /// 完整关键词。
    #[serde(default)]
    pub show_name: String,
    /// 条目属性。
    #[serde(default)]
    pub word_type: i32,
    /// 图标 URL。
    #[serde(default)]
    pub icon: String,
    /// 热词 ID。
    #[serde(default)]
    pub hot_id: i64,
}

/// `/x/v2/search/trending/ranking` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchTrendingRankingData {
    /// 跟踪 ID。
    #[serde(default)]
    pub trackid: String,
    /// 热搜条目列表。
    #[serde(default)]
    pub list: Vec<SearchTrendingRankingItem>,
}

/// `/x/web-interface/wbi/search/all/v2` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchAllParams {
    keyword: String,
    page: Option<u32>,
}

impl SearchAllParams {
    /// 使用非空关键词创建综合搜索参数。
    ///
    /// # Errors
    ///
    /// 关键词为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(keyword: impl Into<String>) -> BpiResult<Self> {
        let keyword = keyword.into();
        if keyword.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "keyword",
                "search keyword must not be empty",
            ));
        }

        Ok(Self {
            keyword,
            page: None,
        })
    }

    /// 指定页码。
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("keyword", self.keyword.clone())];
        if let Some(page) = self.page {
            pairs.push(("page", page.to_string()));
        }
        pairs
    }
}

/// `/x/web-interface/search/square` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchSquareParams {
    limit: u32,
}

impl SearchSquareParams {
    /// 创建热搜榜参数。
    ///
    /// # Errors
    ///
    /// `limit` 不在 `1..=50` 范围内时返回 [`BpiError::InvalidParameter`]。
    pub fn new(limit: u32) -> BpiResult<Self> {
        if !(1..=50).contains(&limit) {
            return Err(BpiError::invalid_parameter(
                "limit",
                "limit must be between 1 and 50",
            ));
        }

        Ok(Self { limit })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("limit", self.limit.to_string()),
            ("platform", "web".to_string()),
        ]
    }
}

/// `/x/topic/pub/search` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchTopicParams {
    keywords: String,
    content: String,
    page: u32,
}

impl SearchTopicParams {
    /// 使用非空关键词创建话题搜索参数。
    ///
    /// # Errors
    ///
    /// 关键词为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(keywords: impl Into<String>) -> BpiResult<Self> {
        let keywords = keywords.into();
        if keywords.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "keywords",
                "keywords must not be empty",
            ));
        }

        Ok(Self {
            keywords,
            content: String::new(),
            page: 1,
        })
    }

    /// 传入动态正文内容，让话题搜索结合正文排序。
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = content.into();
        self
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter(
                "page_num",
                "page must be positive",
            ));
        }

        self.page = page;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("keywords", self.keywords.clone()),
            ("content", self.content.clone()),
        ];
        if self.page == 1 {
            pairs.push(("page_size", "20".to_string()));
            pairs.push(("page_num", "1".to_string()));
        } else {
            pairs.push(("offset", (20 * (self.page - 1)).to_string()));
        }
        pairs.push(("web_location", "333.1365".to_string()));
        pairs
    }
}

/// `/x/v2/search/trending/ranking` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SearchTrendingRankingParams {
    limit: Option<u32>,
}

impl SearchTrendingRankingParams {
    /// 创建默认的 APP 端热搜榜参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 限制返回数量。
    ///
    /// # Errors
    ///
    /// `limit` 不在 `1..=100` 范围内时返回 [`BpiError::InvalidParameter`]。
    pub fn limit(mut self, limit: u32) -> BpiResult<Self> {
        if !(1..=100).contains(&limit) {
            return Err(BpiError::invalid_parameter(
                "limit",
                "limit must be between 1 and 100",
            ));
        }

        self.limit = Some(limit);
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        self.limit
            .map(|limit| vec![("limit", limit.to_string())])
            .unwrap_or_default()
    }
}

impl<'a> SearchClient<'a> {
    /// 执行综合搜索，一次返回视频、用户、番剧等多类结果。
    pub async fn all(&self, params: SearchAllParams) -> BpiResult<SearchAllData> {
        // 已注入 gaia_vtoken 时携带它参与 WBI 签名，风控通过后重放即恢复。
        let mut pairs = params.query_pairs();
        if let Some(token) = self.client.gaia_vtoken_value() {
            pairs.push(("gaia_vtoken", token));
        }
        let signed_params = self.client.sign_wbi_params(pairs).await?;

        self.client
            .get(SEARCH_ALL_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_params)
            .send_bpi_payload_gaia("search.all")
            .await
    }

    /// 获取 Web 端热搜榜。
    pub async fn square(&self, params: SearchSquareParams) -> BpiResult<SearchSquareData> {
        self.client
            .get(SEARCH_SQUARE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("search.square")
            .await
    }

    /// 获取 APP 端热搜榜。
    pub async fn trending_ranking(
        &self,
        params: SearchTrendingRankingParams,
    ) -> BpiResult<SearchTrendingRankingData> {
        self.client
            .get(TRENDING_RANKING_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("search.trending_ranking")
            .await
    }

    /// 获取 APP 端搜索推荐词。
    pub async fn recommend(&self) -> BpiResult<serde_json::Value> {
        self.client
            .get(SEARCH_RECOMMEND_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("from", "2")])
            .send_bpi_payload("search.recommend")
            .await
    }

    /// 搜索发布动态时可选择的话题。
    pub async fn topic_pub_search(
        &self,
        params: SearchTopicParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(TOPIC_PUB_SEARCH_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("search.topic_pub_search")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn search_all_params_reject_blank_keyword() {
        let err = SearchAllParams::new("   ").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "keyword",
                ..
            }
        ));
    }

    #[test]
    fn search_all_params_include_page_when_set() -> BpiResult<()> {
        let params = SearchAllParams::new("rust")?.page(2);

        assert_eq!(
            params.query_pairs(),
            vec![("keyword", "rust".to_string()), ("page", "2".to_string())]
        );
        Ok(())
    }

    #[test]
    fn search_square_params_reject_out_of_range_limit() {
        assert!(SearchSquareParams::new(0).is_err());
        assert!(SearchSquareParams::new(51).is_err());
    }

    #[test]
    fn search_square_params_add_web_platform() -> BpiResult<()> {
        let params = SearchSquareParams::new(10)?;

        assert_eq!(
            params.query_pairs(),
            vec![("limit", "10".to_string()), ("platform", "web".to_string()),]
        );
        Ok(())
    }

    #[test]
    fn trending_ranking_params_are_empty_by_default() {
        assert!(SearchTrendingRankingParams::new().query_pairs().is_empty());
    }

    #[test]
    fn trending_ranking_params_reject_out_of_range_limit() {
        assert!(SearchTrendingRankingParams::new().limit(0).is_err());
        assert!(SearchTrendingRankingParams::new().limit(101).is_err());
    }

    #[test]
    fn search_all_envelope_decodes_grouped_results() -> BpiResult<()> {
        let payload = ApiEnvelope::<SearchAllData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"seid":"123","page":1,"pagesize":20,"numResults":42,"numPages":3,"suggest_keyword":"","result":[{"result_type":"video","data":[{"bvid":"BV1xx411c7mD"}]},{"result_type":"bili_user","data":[]}]}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.num_results, 42);
        assert_eq!(payload.result.len(), 2);
        assert_eq!(payload.group("video").map(|g| g.data.len()), Some(1));
        assert!(payload.group("media_ft").is_none());
        Ok(())
    }

    #[test]
    fn search_all_group_parses_typed_items() -> BpiResult<()> {
        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct MinimalVideo {
            bvid: String,
        }

        let group = SearchAllGroup {
            result_type: "video".to_string(),
            data: vec![serde_json::json!({ "bvid": "BV1xx411c7mD" })],
        };

        assert_eq!(
            group.parse::<MinimalVideo>()?,
            vec![MinimalVideo {
                bvid: "BV1xx411c7mD".to_string()
            }]
        );
        Ok(())
    }

    #[test]
    fn search_square_envelope_decodes_trending_list() -> BpiResult<()> {
        let payload = ApiEnvelope::<SearchSquareData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"trending":{"title":"bilibili","trackid":"1","list":[{"keyword":"rust","show_name":"rust","icon":"","uri":"","goto":""}],"top_list":[]}}}"#,
        )?
        .into_payload()?;

        let trending = payload.trending.ok_or(BpiError::MissingData)?;
        assert_eq!(trending.list.len(), 1);
        assert_eq!(trending.list[0].keyword, "rust");
        Ok(())
    }

    #[test]
    fn trending_ranking_envelope_decodes_positions() -> BpiResult<()> {
        let payload = ApiEnvelope::<SearchTrendingRankingData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"trackid":"1","list":[{"position":1,"keyword":"rust","show_name":"rust","word_type":1,"icon":"","hot_id":42}]}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.list.len(), 1);
        assert_eq!(payload.list[0].position, 1);
        assert_eq!(payload.list[0].hot_id, 42);
        Ok(())
    }

    #[test]
    fn search_all_endpoints_match_documented_urls() {
        assert_eq!(
            SEARCH_ALL_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/wbi/search/all/v2"
        );
        assert_eq!(
            SEARCH_SQUARE_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/search/square"
        );
        assert_eq!(
            TRENDING_RANKING_ENDPOINT,
            "https://app.bilibili.com/x/v2/search/trending/ranking"
        );
    }
}
