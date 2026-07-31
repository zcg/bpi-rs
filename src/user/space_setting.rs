//! 用户空间置顶、代表作、个人 TAG 与扩展关系查询接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/user)

use serde::{Deserialize, Serialize};

use crate::ids::{Aid, Cid, Mid};
use crate::user::UserClient;
use crate::user::model::UserFollowings;
use crate::{BilibiliRequest, BpiError, BpiResult};

const FOLLOWINGS_SEARCH_ENDPOINT: &str = "https://api.bilibili.com/x/relation/followings/search";
const RELATIONS_ENDPOINT: &str = "https://api.bilibili.com/x/relation/relations";
const SAME_FOLLOWINGS_ENDPOINT: &str = "https://api.bilibili.com/x/relation/same/followings";
const WHISPERS_ENDPOINT: &str = "https://api.bilibili.com/x/relation/whispers";
const FRIENDS_ENDPOINT: &str = "https://api.bilibili.com/x/relation/friends";
const TOP_ARC_ENDPOINT: &str = "https://api.bilibili.com/x/space/top/arc";
const TOP_ARC_SET_ENDPOINT: &str = "https://api.bilibili.com/x/space/top/arc/set";
const TOP_ARC_CANCEL_ENDPOINT: &str = "https://api.bilibili.com/x/space/top/arc/cancel";
const MASTERPIECE_ENDPOINT: &str = "https://api.bilibili.com/x/space/masterpiece";
const MASTERPIECE_ADD_ENDPOINT: &str = "https://api.bilibili.com/x/space/masterpiece/add";
const MASTERPIECE_CANCEL_ENDPOINT: &str = "https://api.bilibili.com/x/space/masterpiece/cancel";
const ACC_TAGS_ENDPOINT: &str = "https://api.bilibili.com/x/space/acc/tags";
const ACC_TAGS_SET_ENDPOINT: &str = "https://api.bilibili.com/x/space/acc/tags/set";
const RESERVATION_ENDPOINT: &str = "https://api.bilibili.com/x/space/reservation";
const TAG_SUB_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/space/tag/sub/list";

/// 置顶视频与代表作共用的稿件摘要。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSpaceArchive {
    /// AV 数字视频 ID。
    pub aid: Aid,
    /// BV 字符串视频 ID。
    #[serde(default)]
    pub bvid: String,
    /// 稿件标题。
    #[serde(default)]
    pub title: String,
    /// 稿件封面。
    #[serde(default)]
    pub pic: String,
    /// 稿件简介。
    #[serde(default)]
    pub desc: String,
    /// 分 P 总数。
    #[serde(default)]
    pub videos: u32,
    /// 分区 tid。
    #[serde(default)]
    pub tid: i32,
    /// 子分区名称。
    #[serde(default)]
    pub tname: String,
    /// 发布时间戳。
    #[serde(default)]
    pub pubdate: i64,
    /// 投稿时间戳。
    #[serde(default)]
    pub ctime: i64,
    /// 稿件总时长，单位为秒。
    #[serde(default)]
    pub duration: i64,
    /// 首个分 P 的 cid。
    #[serde(default)]
    pub cid: Option<Cid>,
    /// 置顶或代表作备注。
    #[serde(default)]
    pub reason: String,
}

/// `/x/space/acc/tags` 返回的单条 TAG 记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSpaceTagEntry {
    /// 目标用户 mid。
    #[serde(default)]
    pub mid: Option<Mid>,
    /// TAG 名称列表。
    #[serde(default)]
    pub tags: Vec<String>,
}

/// 分页查询关注明细的通用参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserRelationPageParams {
    mid: Mid,
    page: u32,
    page_size: u32,
}

impl UserRelationPageParams {
    /// 使用默认分页创建参数。
    pub fn new(mid: Mid) -> Self {
        Self {
            mid,
            page: 1,
            page_size: 50,
        }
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

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("vmid", self.mid.to_string()),
            ("pn", self.page.to_string()),
            ("ps", self.page_size.to_string()),
        ]
    }
}

/// `/x/relation/relations` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRelationsParams {
    fids: Vec<Mid>,
}

impl UserRelationsParams {
    /// 使用目标用户 mid 列表创建参数。
    ///
    /// # Errors
    ///
    /// 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(fids: impl IntoIterator<Item = Mid>) -> BpiResult<Self> {
        let fids: Vec<Mid> = fids.into_iter().collect();
        if fids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "fids",
                "at least one mid is required",
            ));
        }

        Ok(Self { fids })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![(
            "fids",
            self.fids
                .iter()
                .map(Mid::to_string)
                .collect::<Vec<_>>()
                .join(","),
        )]
    }
}

/// `/x/relation/followings/search` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserFollowingsSearchParams {
    page: UserRelationPageParams,
    name: String,
}

impl UserFollowingsSearchParams {
    /// 创建关注明细搜索参数。
    ///
    /// # Errors
    ///
    /// 关键词为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(mid: Mid, name: impl Into<String>) -> BpiResult<Self> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "name",
                "search keyword must not be empty",
            ));
        }

        Ok(Self {
            page: UserRelationPageParams::new(mid),
            name,
        })
    }

    /// 指定页码与每页条数。
    ///
    /// # Errors
    ///
    /// 参见 [`UserRelationPageParams::page`]。
    pub fn page(mut self, page: u32, page_size: u32) -> BpiResult<Self> {
        self.page = self.page.page(page, page_size)?;
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = self.page.query_pairs();
        pairs.push(("name", self.name.clone()));
        pairs
    }
}

/// 目标用户 mid 参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserSpaceMidParams {
    mid: Mid,
}

impl UserSpaceMidParams {
    /// 使用已验证的用户 mid 创建参数。
    pub fn new(mid: Mid) -> Self {
        Self { mid }
    }

    pub(crate) fn vmid_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("vmid", self.mid.to_string())]
    }

    pub(crate) fn mid_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("mid", self.mid.to_string())]
    }
}

/// 置顶视频与代表作的设置参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSpaceArchiveParams {
    aid: Aid,
    reason: Option<String>,
}

impl UserSpaceArchiveParams {
    /// 使用已验证的 AV 号创建参数。
    pub fn new(aid: Aid) -> Self {
        Self { aid, reason: None }
    }

    /// 设置置顶或代表作备注，最长 40 个字符。
    ///
    /// # Errors
    ///
    /// 备注超过 40 个字符时返回 [`BpiError::InvalidParameter`]。
    pub fn reason(mut self, reason: impl Into<String>) -> BpiResult<Self> {
        let reason = reason.into();
        if reason.chars().count() > 40 {
            return Err(BpiError::invalid_parameter(
                "reason",
                "reason must not exceed 40 characters",
            ));
        }

        self.reason = Some(reason);
        Ok(self)
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("aid", self.aid.to_string())];
        if let Some(reason) = &self.reason {
            pairs.push(("reason", reason.clone()));
        }
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }

    pub(crate) fn cancel_form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![("aid", self.aid.to_string()), ("csrf", csrf.to_string())]
    }
}

/// `/x/space/acc/tags/set` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSpaceTagsParams {
    tags: Vec<String>,
}

impl UserSpaceTagsParams {
    /// 创建个人 TAG 设置参数。
    ///
    /// Bilibili 最多接受 5 个 TAG，每个不超过 10 个字符。
    ///
    /// # Errors
    ///
    /// TAG 数量超过 5 个、单个 TAG 超过 10 个字符或包含空白 TAG 时返回
    /// [`BpiError::InvalidParameter`]。
    pub fn new(tags: impl IntoIterator<Item = impl Into<String>>) -> BpiResult<Self> {
        let tags: Vec<String> = tags.into_iter().map(Into::into).collect();

        if tags.len() > 5 {
            return Err(BpiError::invalid_parameter(
                "tags",
                "at most 5 tags are allowed",
            ));
        }
        for tag in &tags {
            if tag.trim().is_empty() {
                return Err(BpiError::invalid_parameter("tags", "tag must not be empty"));
            }
            if tag.chars().count() > 10 {
                return Err(BpiError::invalid_parameter(
                    "tags",
                    "tag must not exceed 10 characters",
                ));
            }
        }

        Ok(Self { tags })
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![("tags", self.tags.join(",")), ("csrf", csrf.to_string())]
    }
}

impl<'a> UserClient<'a> {
    /// 批量查询当前账号与多个用户的关系。
    ///
    /// 返回以 mid 为键的关系状态映射，条目结构与 `/x/relation` 单查一致。
    pub async fn relations(
        &self,
        params: UserRelationsParams,
    ) -> BpiResult<std::collections::HashMap<String, serde_json::Value>> {
        self.client
            .get(RELATIONS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.relations")
            .await
    }

    /// 在指定用户的关注明细中按昵称搜索。
    pub async fn followings_search(
        &self,
        params: UserFollowingsSearchParams,
    ) -> BpiResult<UserFollowings> {
        self.client
            .get(FOLLOWINGS_SEARCH_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.followings_search")
            .await
    }

    /// 查询当前账号与目标用户的共同关注。
    pub async fn same_followings(
        &self,
        params: UserRelationPageParams,
    ) -> BpiResult<UserFollowings> {
        self.client
            .get(SAME_FOLLOWINGS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.same_followings")
            .await
    }

    /// 查询当前账号的悄悄关注明细。
    pub async fn whispers(&self) -> BpiResult<UserFollowings> {
        self.client
            .get(WHISPERS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("user.whispers")
            .await
    }

    /// 查询当前账号的互相关注明细。
    pub async fn friends(&self) -> BpiResult<UserFollowings> {
        self.client
            .get(FRIENDS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("user.friends")
            .await
    }

    /// 查询用户的置顶视频。
    ///
    /// 用户没有设置置顶视频时返回 `None`。
    pub async fn top_archive(
        &self,
        params: UserSpaceMidParams,
    ) -> BpiResult<Option<UserSpaceArchive>> {
        self.client
            .get(TOP_ARC_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.vmid_query_pairs())
            .send_bpi_optional_payload("user.top_archive")
            .await
    }

    /// 设置当前账号的置顶视频。
    pub async fn set_top_archive(&self, params: UserSpaceArchiveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOP_ARC_SET_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.set_top_archive")
            .await
            .map(|_| ())
    }

    /// 取消当前账号的置顶视频。
    pub async fn cancel_top_archive(&self) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(TOP_ARC_CANCEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&[("csrf", csrf.as_str())])
            .send_bpi_optional_payload::<serde_json::Value>("user.cancel_top_archive")
            .await
            .map(|_| ())
    }

    /// 查询用户的代表作视频列表。
    pub async fn masterpieces(
        &self,
        params: UserSpaceMidParams,
    ) -> BpiResult<Vec<UserSpaceArchive>> {
        self.client
            .get(MASTERPIECE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.vmid_query_pairs())
            .send_bpi_payload("user.masterpieces")
            .await
    }

    /// 添加一个代表作视频。
    pub async fn add_masterpiece(&self, params: UserSpaceArchiveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(MASTERPIECE_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.add_masterpiece")
            .await
            .map(|_| ())
    }

    /// 删除一个代表作视频。
    pub async fn cancel_masterpiece(&self, params: UserSpaceArchiveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(MASTERPIECE_CANCEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.cancel_form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.cancel_masterpiece")
            .await
            .map(|_| ())
    }

    /// 查询用户的个人 TAG。
    pub async fn space_tags(
        &self,
        params: UserSpaceMidParams,
    ) -> BpiResult<Option<Vec<UserSpaceTagEntry>>> {
        self.client
            .get(ACC_TAGS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.mid_query_pairs())
            .send_bpi_optional_payload("user.space_tags")
            .await
    }

    /// 设置当前账号的个人 TAG。
    pub async fn set_space_tags(&self, params: UserSpaceTagsParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(ACC_TAGS_SET_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.set_space_tags")
            .await
            .map(|_| ())
    }

    /// 获取用户空间的预约列表。
    pub async fn space_reservations(&self, mid: Mid) -> BpiResult<serde_json::Value> {
        self.client
            .get(RESERVATION_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("mid", mid.to_string())])
            .send_bpi_payload("user.space_reservations")
            .await
    }

    /// 获取用户关注的 TAG / 话题列表（需要登录）。
    pub async fn tag_sub_list(&self) -> BpiResult<serde_json::Value> {
        self.client
            .get(TAG_SUB_LIST_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("user.tag_sub_list")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const TEST_MID: u64 = 1001;
    const TEST_AID: u64 = 12_345;

    fn mid() -> BpiResult<Mid> {
        Mid::new(TEST_MID)
    }

    fn aid() -> BpiResult<Aid> {
        Aid::new(TEST_AID)
    }

    #[test]
    fn relation_page_params_use_default_paging() -> BpiResult<()> {
        let params = UserRelationPageParams::new(mid()?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("vmid", TEST_MID.to_string()),
                ("pn", "1".to_string()),
                ("ps", "50".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn relation_page_params_reject_zero_page() -> BpiResult<()> {
        let err = UserRelationPageParams::new(mid()?).page(0, 20).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "pn", .. }
        ));
        Ok(())
    }

    #[test]
    fn relation_page_params_reject_oversized_page_size() -> BpiResult<()> {
        let err = UserRelationPageParams::new(mid()?).page(1, 51).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "ps", .. }
        ));
        Ok(())
    }

    #[test]
    fn followings_search_params_append_keyword() -> BpiResult<()> {
        let params = UserFollowingsSearchParams::new(mid()?, "bilibili")?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("vmid", TEST_MID.to_string()),
                ("pn", "1".to_string()),
                ("ps", "50".to_string()),
                ("name", "bilibili".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn followings_search_params_reject_blank_keyword() -> BpiResult<()> {
        let err = UserFollowingsSearchParams::new(mid()?, "  ").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "name", .. }
        ));
        Ok(())
    }

    #[test]
    fn space_archive_params_omit_reason_when_unset() -> BpiResult<()> {
        let params = UserSpaceArchiveParams::new(aid()?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("aid", TEST_AID.to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn space_archive_params_reject_long_reason() -> BpiResult<()> {
        let err = UserSpaceArchiveParams::new(aid()?)
            .reason("x".repeat(41))
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "reason",
                ..
            }
        ));
        Ok(())
    }

    #[test]
    fn space_tags_params_join_with_comma() -> BpiResult<()> {
        let params = UserSpaceTagsParams::new(["minecraft", "技术宅"])?;

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("tags", "minecraft,技术宅".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn space_tags_params_reject_more_than_five_tags() {
        let err = UserSpaceTagsParams::new(["a", "b", "c", "d", "e", "f"]).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "tags", .. }
        ));
    }

    #[test]
    fn space_tags_params_reject_long_tag() {
        let err = UserSpaceTagsParams::new(["x".repeat(11)]).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "tags", .. }
        ));
    }

    #[test]
    fn top_archive_envelope_decodes_archive_summary() -> BpiResult<()> {
        let payload = ApiEnvelope::<UserSpaceArchive>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"aid":12345,"bvid":"BV1xx411c7mD","title":"t","pic":"","desc":"","videos":1,"tid":17,"tname":"","pubdate":0,"ctime":0,"duration":60,"cid":67890,"reason":"note"}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.aid.get(), TEST_AID);
        assert_eq!(payload.reason, "note");
        Ok(())
    }

    #[test]
    fn top_archive_envelope_allows_missing_data() -> BpiResult<()> {
        let payload =
            ApiEnvelope::<UserSpaceArchive>::from_slice(br#"{"code":0,"message":"0","ttl":1}"#)?
                .into_optional_payload()?;

        assert!(payload.is_none());
        Ok(())
    }

    #[test]
    fn space_tags_envelope_decodes_entries() -> BpiResult<()> {
        let payload = ApiEnvelope::<Vec<UserSpaceTagEntry>>::from_slice(
            r#"{"code":0,"message":"0","ttl":1,"data":[{"mid":1001,"tags":["技术宅"]}]}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0].tags, vec!["技术宅".to_string()]);
        Ok(())
    }

    #[test]
    fn user_space_setting_endpoints_match_documented_urls() {
        assert_eq!(
            FOLLOWINGS_SEARCH_ENDPOINT,
            "https://api.bilibili.com/x/relation/followings/search"
        );
        assert_eq!(
            SAME_FOLLOWINGS_ENDPOINT,
            "https://api.bilibili.com/x/relation/same/followings"
        );
        assert_eq!(
            WHISPERS_ENDPOINT,
            "https://api.bilibili.com/x/relation/whispers"
        );
        assert_eq!(
            FRIENDS_ENDPOINT,
            "https://api.bilibili.com/x/relation/friends"
        );
        assert_eq!(TOP_ARC_ENDPOINT, "https://api.bilibili.com/x/space/top/arc");
        assert_eq!(
            MASTERPIECE_ENDPOINT,
            "https://api.bilibili.com/x/space/masterpiece"
        );
        assert_eq!(
            ACC_TAGS_ENDPOINT,
            "https://api.bilibili.com/x/space/acc/tags"
        );
    }
}
