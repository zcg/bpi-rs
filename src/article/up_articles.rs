//! 用户专栏文章与文集列表接口
//!
//! 参考 openapi `x_space_wbi_article` / `x_article_up_lists` 的定义。

use serde::{Deserialize, Serialize};

use crate::article::ArticleClient;
use crate::ids::Mid;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SPACE_ARTICLES_ENDPOINT: &str = "https://api.bilibili.com/x/space/wbi/article";
const UP_LISTS_ENDPOINT: &str = "https://api.bilibili.com/x/article/up/lists";

/// `/x/space/wbi/article` 返回的载荷。
///
/// 文章条目结构与专栏列表一致但随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArticleSpaceList {
    /// 文章条目。
    #[serde(default)]
    pub articles: Option<Vec<serde_json::Value>>,
    /// 分页信息。
    #[serde(default)]
    pub pn: u32,
    /// 每页条数。
    #[serde(default)]
    pub ps: u32,
    /// 文章总数。
    #[serde(default)]
    pub count: u64,
}

/// `/x/article/up/lists` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArticleUpLists {
    /// 文集列表。
    #[serde(default)]
    pub lists: Option<Vec<serde_json::Value>>,
    /// 文集总数。
    #[serde(default)]
    pub total: u64,
}

/// 用户专栏文章排序方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArticleSpaceSort {
    /// 最新发布。
    #[default]
    PublishTime,
    /// 最多阅读。
    View,
    /// 最多收藏。
    Fav,
}

impl ArticleSpaceSort {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::PublishTime => "publish_time",
            Self::View => "view",
            Self::Fav => "fav",
        }
    }
}

/// `/x/space/wbi/article` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArticleSpaceListParams {
    mid: Mid,
    page: u32,
    page_size: u32,
    sort: ArticleSpaceSort,
}

impl ArticleSpaceListParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(mid: Mid) -> Self {
        Self {
            mid,
            page: 1,
            page_size: 30,
            sort: ArticleSpaceSort::default(),
        }
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码为 0 或每页条数不在 `1..=30` 范围内时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }
        if !(1..=30).contains(&page_size) {
            return Err(BpiError::invalid_parameter(
                "ps",
                "page size must be between 1 and 30",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    /// 指定排序方式。
    pub fn sort(mut self, sort: ArticleSpaceSort) -> Self {
        self.sort = sort;
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mid", self.mid.to_string()),
            ("pn", self.page.to_string()),
            ("ps", self.page_size.to_string()),
            ("sort", self.sort.as_query_value().to_string()),
        ]
    }
}

/// `/x/article/up/lists` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArticleUpListsParams {
    mid: Mid,
    sort_by_view: bool,
}

impl ArticleUpListsParams {
    /// 使用目标用户 mid 创建参数，默认按更新时间排序。
    pub fn new(mid: Mid) -> Self {
        Self {
            mid,
            sort_by_view: false,
        }
    }

    /// 按阅读量排序。
    pub fn sort_by_view(mut self, sort_by_view: bool) -> Self {
        self.sort_by_view = sort_by_view;
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mid", self.mid.to_string()),
            (
                "sort",
                if self.sort_by_view { "1" } else { "0" }.to_string(),
            ),
        ]
    }
}

impl<'a> ArticleClient<'a> {
    /// 获取用户的专栏文章列表（WBI 签名）。
    pub async fn space_articles(
        &self,
        params: ArticleSpaceListParams,
    ) -> BpiResult<ArticleSpaceList> {
        let signed_params = self.client.sign_wbi_params(params.query_pairs()).await?;

        self.client
            .get(SPACE_ARTICLES_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_params)
            .send_bpi_payload("article.space_articles")
            .await
    }

    /// 获取用户的专栏文集列表。
    pub async fn up_lists(&self, params: ArticleUpListsParams) -> BpiResult<ArticleUpLists> {
        self.client
            .get(UP_LISTS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("article.up_lists")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    fn mid() -> BpiResult<Mid> {
        Mid::new(1001)
    }

    #[test]
    fn space_list_params_apply_defaults() -> BpiResult<()> {
        let params = ArticleSpaceListParams::new(mid()?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("mid", "1001".to_string()),
                ("pn", "1".to_string()),
                ("ps", "30".to_string()),
                ("sort", "publish_time".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn space_list_params_reject_oversized_page_size() -> BpiResult<()> {
        assert!(ArticleSpaceListParams::new(mid()?).page(1, 31).is_err());
        Ok(())
    }

    #[test]
    fn up_lists_params_toggle_sort() -> BpiResult<()> {
        let params = ArticleUpListsParams::new(mid()?).sort_by_view(true);

        assert!(params.query_pairs().contains(&("sort", "1".to_string())));
        Ok(())
    }

    #[test]
    fn up_lists_envelope_decodes_totals() -> BpiResult<()> {
        let payload = ApiEnvelope::<ArticleUpLists>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"lists":[{"id":1}],"total":1}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.total, 1);
        assert_eq!(payload.lists.map(|lists| lists.len()), Some(1));
        Ok(())
    }

    #[test]
    fn article_space_endpoints_match_documented_urls() {
        assert_eq!(
            SPACE_ARTICLES_ENDPOINT,
            "https://api.bilibili.com/x/space/wbi/article"
        );
        assert_eq!(
            UP_LISTS_ENDPOINT,
            "https://api.bilibili.com/x/article/up/lists"
        );
    }
}
