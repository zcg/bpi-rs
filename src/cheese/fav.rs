//! 课程收藏与空间课程列表接口
//!
//! 参考 PiliPlus `FavHttp.favPugv` / `MemberHttp.spaceCheese` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::cheese::CheeseClient;
use crate::ids::{Mid, SeasonId};
use crate::{BilibiliRequest, BpiError, BpiResult};

const FAVORITE_PAGE_ENDPOINT: &str = "https://api.bilibili.com/pugv/app/web/favorite/page";
const FAVORITE_ADD_ENDPOINT: &str = "https://api.bilibili.com/pugv/app/web/favorite/add";
const FAVORITE_DEL_ENDPOINT: &str = "https://api.bilibili.com/pugv/app/web/favorite/del";
const SEASON_PAGE_ENDPOINT: &str = "https://api.bilibili.com/pugv/app/web/season/page";

/// `/pugv/app/web/favorite/page` 返回的载荷。
///
/// 课程条目结构随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheeseFavList {
    /// 课程条目。
    #[serde(default)]
    pub list: Option<Vec<serde_json::Value>>,
    /// 课程总数。
    #[serde(default)]
    pub total: u64,
    /// 当前页码。
    #[serde(default)]
    pub pn: u32,
}

/// 课程收藏列表参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheeseFavListParams {
    mid: Mid,
    page: u32,
}

impl CheeseFavListParams {
    /// 使用用户 mid 创建参数。
    pub fn new(mid: Mid) -> Self {
        Self { mid, page: 1 }
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }

        self.page = page;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mid", self.mid.to_string()),
            ("ps", "20".to_string()),
            ("pn", self.page.to_string()),
            ("web_location", "333.1387".to_string()),
        ]
    }
}

/// 课程收藏操作参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheeseFavMutationParams {
    season_id: SeasonId,
}

impl CheeseFavMutationParams {
    /// 使用课程 season_id 创建参数。
    pub fn new(season_id: SeasonId) -> Self {
        Self { season_id }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("season_id", self.season_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 空间课程列表参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheeseSpaceParams {
    mid: Mid,
    page: u32,
}

impl CheeseSpaceParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(mid: Mid) -> Self {
        Self { mid, page: 1 }
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }

        self.page = page;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mid", self.mid.to_string()),
            ("pn", self.page.to_string()),
            ("ps", "30".to_string()),
            ("web_location", "333.1387".to_string()),
        ]
    }
}

impl<'a> CheeseClient<'a> {
    /// 获取用户收藏的课程列表。
    pub async fn fav_list(&self, params: CheeseFavListParams) -> BpiResult<CheeseFavList> {
        self.client
            .get(FAVORITE_PAGE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("cheese.fav_list")
            .await
    }

    /// 收藏课程。
    pub async fn add_fav(&self, params: CheeseFavMutationParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FAVORITE_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("cheese.add_fav")
            .await
            .map(|_| ())
    }

    /// 取消收藏课程。
    pub async fn del_fav(&self, params: CheeseFavMutationParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FAVORITE_DEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("cheese.del_fav")
            .await
            .map(|_| ())
    }

    /// 获取用户空间中的课程列表。
    pub async fn space_cheese(&self, params: CheeseSpaceParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(SEASON_PAGE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("cheese.space_cheese")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mid() -> BpiResult<Mid> {
        Mid::new(1001)
    }

    fn season_id() -> BpiResult<SeasonId> {
        SeasonId::new(2002)
    }

    #[test]
    fn fav_list_params_use_fixed_page_size() -> BpiResult<()> {
        let pairs = CheeseFavListParams::new(mid()?).query_pairs();

        assert!(pairs.contains(&("ps", "20".to_string())));
        assert!(pairs.contains(&("web_location", "333.1387".to_string())));
        Ok(())
    }

    #[test]
    fn fav_mutation_params_serialize_season_id() -> BpiResult<()> {
        let params = CheeseFavMutationParams::new(season_id()?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("season_id", "2002".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn space_params_reject_zero_page() -> BpiResult<()> {
        assert!(CheeseSpaceParams::new(mid()?).page(0).is_err());
        Ok(())
    }

    #[test]
    fn cheese_fav_endpoints_match_documented_urls() {
        assert_eq!(
            FAVORITE_PAGE_ENDPOINT,
            "https://api.bilibili.com/pugv/app/web/favorite/page"
        );
        assert_eq!(
            FAVORITE_ADD_ENDPOINT,
            "https://api.bilibili.com/pugv/app/web/favorite/add"
        );
        assert_eq!(
            FAVORITE_DEL_ENDPOINT,
            "https://api.bilibili.com/pugv/app/web/favorite/del"
        );
        assert_eq!(
            SEASON_PAGE_ENDPOINT,
            "https://api.bilibili.com/pugv/app/web/season/page"
        );
    }
}
