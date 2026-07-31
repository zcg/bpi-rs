//! 黑名单、分组成员、特别关注与分组排序接口
//!
//! 参考 PiliPlus `Api.blackLst` / `Api.followUpGroup` / `Api.addSpecial` /
//! `Api.sortFollowTag` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::ids::Mid;
use crate::user::UserClient;
use crate::user::model::UserFollowing;
use crate::{BilibiliRequest, BpiError, BpiResult};

const BLACKS_ENDPOINT: &str = "https://api.bilibili.com/x/relation/blacks";
const TAG_MEMBERS_ENDPOINT: &str = "https://api.bilibili.com/x/relation/tag";
const SPECIAL_ADD_ENDPOINT: &str = "https://api.bilibili.com/x/relation/tag/special/add";
const SPECIAL_DEL_ENDPOINT: &str = "https://api.bilibili.com/x/relation/tag/special/del";
const TAGS_UPDATE_SORT_ENDPOINT: &str = "https://api.bilibili.com/x/relation/tags/update_sort";
const SPECIAL_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/relation/tag/special";
const USER_TAG_ENDPOINT: &str = "https://api.bilibili.com/x/relation/tag/user";

/// `/x/relation/blacks` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserBlacklist {
    /// 黑名单用户列表。
    #[serde(default)]
    pub list: Vec<UserFollowing>,
    /// 黑名单总数。
    #[serde(default)]
    pub total: u64,
    /// 关系 schema 版本。
    #[serde(default)]
    pub re_version: u64,
}

/// `/x/relation/blacks` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserBlacklistParams {
    page: u32,
    page_size: u32,
}

impl Default for UserBlacklistParams {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 50,
        }
    }
}

impl UserBlacklistParams {
    /// 创建默认分页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码为 0 或每页条数不在 `1..=50` 范围内时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }
        if !(1..=50).contains(&page_size) {
            return Err(BpiError::invalid_parameter(
                "ps",
                "page size must be between 1 and 50",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    fn query_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("pn", self.page.to_string()),
            ("ps", self.page_size.to_string()),
            ("re_version", "0".to_string()),
            ("jsonp", "jsonp".to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/relation/tag` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserTagMembersParams {
    mid: Mid,
    tag_id: i64,
    page: u32,
    page_size: u32,
}

impl UserTagMembersParams {
    /// 使用用户 mid 与分组 ID 创建参数。
    ///
    /// `tag_id` 为 `-10` 表示特别关注，`0` 表示默认分组。
    pub fn new(mid: Mid, tag_id: i64) -> Self {
        Self {
            mid,
            tag_id,
            page: 1,
            page_size: 20,
        }
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 页码或每页条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }
        if page_size == 0 {
            return Err(BpiError::invalid_parameter(
                "ps",
                "page size must be positive",
            ));
        }

        self.page = page;
        self.page_size = page_size;
        Ok(self)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mid", self.mid.to_string()),
            ("tagid", self.tag_id.to_string()),
            ("pn", self.page.to_string()),
            ("ps", self.page_size.to_string()),
        ]
    }
}

/// 特别关注操作的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserSpecialFollowParams {
    fid: Mid,
}

impl UserSpecialFollowParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(fid: Mid) -> Self {
        Self { fid }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![("fid", self.fid.to_string()), ("csrf", csrf.to_string())]
    }
}

/// `/x/relation/tags/update_sort` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserTagSortParams {
    tag_ids: Vec<i64>,
}

impl UserTagSortParams {
    /// 使用排序后的分组 ID 列表创建参数。
    ///
    /// # Errors
    ///
    /// 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(tag_ids: impl IntoIterator<Item = i64>) -> BpiResult<Self> {
        let tag_ids: Vec<i64> = tag_ids.into_iter().collect();
        if tag_ids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "tagids",
                "at least one tag id is required",
            ));
        }

        Ok(Self { tag_ids })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            (
                "tagids",
                self.tag_ids
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> UserClient<'a> {
    /// 获取当前账号的黑名单列表。
    pub async fn blacklist(&self, params: UserBlacklistParams) -> BpiResult<UserBlacklist> {
        let csrf = self.client.csrf()?;

        self.client
            .get(BLACKS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs(&csrf))
            .send_bpi_payload("user.blacklist")
            .await
    }

    /// 获取指定关注分组下的用户列表。
    pub async fn tag_members(&self, params: UserTagMembersParams) -> BpiResult<Vec<UserFollowing>> {
        self.client
            .get(TAG_MEMBERS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.tag_members")
            .await
    }

    /// 添加特别关注。
    pub async fn add_special_follow(&self, params: UserSpecialFollowParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SPECIAL_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.add_special_follow")
            .await
            .map(|_| ())
    }

    /// 移除特别关注。
    pub async fn remove_special_follow(&self, params: UserSpecialFollowParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SPECIAL_DEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.remove_special_follow")
            .await
            .map(|_| ())
    }

    /// 更新关注分组的排序。
    pub async fn sort_tags(&self, params: UserTagSortParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TAGS_UPDATE_SORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.sort_tags")
            .await
            .map(|_| ())
    }

    /// 获取当前账号的特别关注列表。
    pub async fn special_follow_list(&self) -> BpiResult<Vec<UserFollowing>> {
        self.client
            .get(SPECIAL_LIST_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("user.special_follow_list")
            .await
    }

    /// 查询目标用户被分在了哪个关注分组。
    pub async fn user_tag(&self, mid: Mid) -> BpiResult<serde_json::Value> {
        self.client
            .get(USER_TAG_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("mid", mid.to_string())])
            .send_bpi_payload("user.user_tag")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn blacklist_params_use_default_paging() {
        assert_eq!(
            UserBlacklistParams::new().query_pairs("csrf-token"),
            vec![
                ("pn", "1".to_string()),
                ("ps", "50".to_string()),
                ("re_version", "0".to_string()),
                ("jsonp", "jsonp".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
    }

    #[test]
    fn blacklist_params_reject_oversized_page_size() {
        assert!(UserBlacklistParams::new().page(1, 51).is_err());
    }

    #[test]
    fn tag_members_params_allow_special_follow_id() -> BpiResult<()> {
        let params = UserTagMembersParams::new(Mid::new(1001)?, -10);

        assert!(params.query_pairs().contains(&("tagid", "-10".to_string())));
        Ok(())
    }

    #[test]
    fn special_follow_params_serialize_fid() -> BpiResult<()> {
        let params = UserSpecialFollowParams::new(Mid::new(1001)?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("fid", "1001".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn tag_sort_params_join_ids() -> BpiResult<()> {
        let params = UserTagSortParams::new([-10, 0, 42])?;

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("tagids", "-10,0,42".to_string()))
        );
        Ok(())
    }

    #[test]
    fn tag_sort_params_reject_empty_list() {
        assert!(UserTagSortParams::new([]).is_err());
    }

    #[test]
    fn blacklist_envelope_decodes_following_entries() -> BpiResult<()> {
        let payload = ApiEnvelope::<UserBlacklist>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"list":[{"mid":1001,"attribute":128,"mtime":1700000000,"tag":null,"special":0,"uname":"blocked","face":"","sign":"","face_nft":0,"official_verify":null}],"total":1,"re_version":0}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.total, 1);
        assert_eq!(payload.list[0].mid.get(), 1001);
        Ok(())
    }

    #[test]
    fn relation_extra_endpoints_match_documented_urls() {
        assert_eq!(
            BLACKS_ENDPOINT,
            "https://api.bilibili.com/x/relation/blacks"
        );
        assert_eq!(
            TAG_MEMBERS_ENDPOINT,
            "https://api.bilibili.com/x/relation/tag"
        );
        assert_eq!(
            SPECIAL_ADD_ENDPOINT,
            "https://api.bilibili.com/x/relation/tag/special/add"
        );
        assert_eq!(
            SPECIAL_DEL_ENDPOINT,
            "https://api.bilibili.com/x/relation/tag/special/del"
        );
        assert_eq!(
            TAGS_UPDATE_SORT_ENDPOINT,
            "https://api.bilibili.com/x/relation/tags/update_sort"
        );
    }
}
