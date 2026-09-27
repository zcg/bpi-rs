//! 收藏夹订阅、合集订阅与批量收藏扩展接口
//!
//! 参考 PiliPlus `FavHttp` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::fav::FavClient;
use crate::ids::{MediaId, Mid, SeasonId};
use crate::login::login_action::app_sms::AppSignParams;
use crate::sign::app::AppSigner;
use crate::{BilibiliRequest, BpiError, BpiResult};

const FOLDER_FAV_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/folder/fav";
const FOLDER_UNFAV_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/folder/unfav";
const SEASON_FAV_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/season/fav";
const SEASON_UNFAV_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/season/unfav";
const RESOURCE_BATCH_DEAL_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/resource/batch-deal";
const RESOURCE_UNFAV_ALL_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/resource/unfav-all";
const SEASON_LIST_ENDPOINT: &str = "https://api.bilibili.com/x/space/fav/season/list";
const CREATED_LIST_PAGED_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/folder/created/list";
const FOLDER_SORT_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/folder/sort";
const RESOURCE_SORT_ENDPOINT: &str = "https://api.bilibili.com/x/v3/fav/resource/sort";

/// `/x/space/fav/season/list` 返回的载荷。
///
/// 条目结构随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavSeasonList {
    /// 合集信息。
    #[serde(default)]
    pub info: Option<serde_json::Value>,
    /// 合集内条目。
    #[serde(default)]
    pub medias: Option<Vec<serde_json::Value>>,
}

/// 以收藏夹 media_id 为唯一参数的操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FavFolderSubscribeParams {
    media_id: MediaId,
}

impl FavFolderSubscribeParams {
    /// 使用已验证的收藏夹 ID 创建参数。
    pub fn new(media_id: MediaId) -> Self {
        Self { media_id }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("media_id", self.media_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 以合集 season_id 为唯一参数的操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FavSeasonSubscribeParams {
    season_id: SeasonId,
}

impl FavSeasonSubscribeParams {
    /// 使用已验证的合集 ID 创建参数。
    pub fn new(season_id: SeasonId) -> Self {
        Self { season_id }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("platform", "web".to_string()),
            ("season_id", self.season_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/v3/fav/resource/batch-deal` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FavBatchDealParams {
    rid: u64,
    add_media_ids: Vec<String>,
    del_media_ids: Vec<String>,
}

impl FavBatchDealParams {
    /// 创建批量选夹收藏参数。
    ///
    /// `rid` 是稿件 avid；两个列表不能同时为空。
    ///
    /// # Errors
    ///
    /// `rid` 为 0、两个列表均为空或包含非数字 ID 时返回
    /// [`BpiError::InvalidParameter`]。
    pub fn new(
        rid: u64,
        add_media_ids: impl IntoIterator<Item = impl Into<String>>,
        del_media_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> BpiResult<Self> {
        if rid == 0 {
            return Err(BpiError::invalid_parameter("rid", "id must be non-zero"));
        }

        let add_media_ids = normalize_ids("add_media_ids", add_media_ids)?;
        let del_media_ids = normalize_ids("del_media_ids", del_media_ids)?;

        if add_media_ids.is_empty() && del_media_ids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "media_ids",
                "at least one add or delete media id is required",
            ));
        }

        Ok(Self {
            rid,
            add_media_ids,
            del_media_ids,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("resources", format!("{}:2", self.rid)),
            ("add_media_ids", self.add_media_ids.join(",")),
            ("del_media_ids", self.del_media_ids.join(",")),
            ("csrf", csrf.to_string()),
        ]
    }
}

fn normalize_ids(
    field: &'static str,
    values: impl IntoIterator<Item = impl Into<String>>,
) -> BpiResult<Vec<String>> {
    values
        .into_iter()
        .map(|value| {
            let value = value.into();
            let trimmed = value.trim();
            if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
                return Err(BpiError::invalid_parameter(field, "id must be numeric"));
            }
            Ok(trimmed.to_string())
        })
        .collect()
}

/// `/x/v3/fav/resource/unfav-all` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FavUnfavAllParams {
    rid: u64,
}

impl FavUnfavAllParams {
    /// 使用稿件 avid 创建参数。
    ///
    /// # Errors
    ///
    /// `rid` 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(rid: u64) -> BpiResult<Self> {
        if rid == 0 {
            return Err(BpiError::invalid_parameter("rid", "id must be non-zero"));
        }

        Ok(Self { rid })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("rid", self.rid.to_string()),
            ("type", "2".to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/space/fav/season/list` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FavSeasonListParams {
    season_id: SeasonId,
    page: u32,
    page_size: u32,
}

impl FavSeasonListParams {
    /// 使用已验证的合集 ID 创建参数，默认第 1 页、每页 20 条。
    pub fn new(season_id: SeasonId) -> Self {
        Self {
            season_id,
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
            ("season_id", self.season_id.to_string()),
            ("ps", self.page_size.to_string()),
            ("pn", self.page.to_string()),
        ]
    }
}

/// 用户创建的分页收藏夹列表参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FavCreatedPagedParams {
    up_mid: Mid,
    page: u32,
    page_size: u32,
}

impl FavCreatedPagedParams {
    /// 使用目标用户 mid 创建参数，默认第 1 页、每页 20 条。
    pub fn new(up_mid: Mid) -> Self {
        Self {
            up_mid,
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
            ("pn", self.page.to_string()),
            ("ps", self.page_size.to_string()),
            ("up_mid", self.up_mid.to_string()),
        ]
    }
}

/// 收藏夹排序参数。
///
/// 与 PiliPlus `FavHttp.sortFavFolder` 一致：`sort` 与 `csrf` 均参与 APP 签名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FavFolderSortParams {
    sort: Vec<u64>,
    csrf: String,
    app_sign: AppSignParams,
}

impl FavFolderSortParams {
    /// 使用排序后的收藏夹 ID 序列创建参数。
    ///
    /// # Errors
    ///
    /// 序列为空或 `csrf` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        sort: impl IntoIterator<Item = u64>,
        csrf: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let sort: Vec<u64> = sort.into_iter().collect();
        if sort.is_empty() {
            return Err(BpiError::invalid_parameter(
                "sort",
                "at least one id is required",
            ));
        }
        let csrf = csrf.into();
        if csrf.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "csrf",
                "value must not be empty",
            ));
        }

        Ok(Self {
            sort,
            csrf,
            app_sign,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集（含 `csrf`）
    /// 计算，之后再修改字段不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .form_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    pub fn new_signed(
        sort: impl IntoIterator<Item = u64>,
        csrf: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(sort, csrf, AppSignParams::placeholder(signer.appkey(), ts))?;
        params.sign_with(signer, ts)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "sort",
                self.sort
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            ("csrf", self.csrf.clone()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
}

/// 收藏夹内容排序参数。
///
/// 与 PiliPlus `FavHttp.sortFav` 一致：`media_id`、`sort` 与 `csrf` 均参与
/// APP 签名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FavResourceSortParams {
    media_id: MediaId,
    sort: Vec<String>,
    csrf: String,
    app_sign: AppSignParams,
}

impl FavResourceSortParams {
    /// 使用收藏夹 ID 与排序后的内容标识序列创建参数。
    ///
    /// 内容标识形如 `{avid}:{type}`。
    ///
    /// # Errors
    ///
    /// 内容序列为空或 `csrf` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        media_id: MediaId,
        sort: impl IntoIterator<Item = impl Into<String>>,
        csrf: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let sort: Vec<String> = sort.into_iter().map(Into::into).collect();
        if sort.is_empty() {
            return Err(BpiError::invalid_parameter(
                "sort",
                "at least one entry is required",
            ));
        }
        let csrf = csrf.into();
        if csrf.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "csrf",
                "value must not be empty",
            ));
        }

        Ok(Self {
            media_id,
            sort,
            csrf,
            app_sign,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集（含 `csrf`）
    /// 计算，之后再修改字段不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .form_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    pub fn new_signed(
        media_id: MediaId,
        sort: impl IntoIterator<Item = impl Into<String>>,
        csrf: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            media_id,
            sort,
            csrf,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("media_id", self.media_id.to_string()),
            ("sort", self.sort.join(",")),
            ("csrf", self.csrf.clone()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
}

impl<'a> FavClient<'a> {
    /// 获取用户创建的分页收藏夹列表。
    pub async fn created_list_paged(
        &self,
        params: FavCreatedPagedParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(CREATED_LIST_PAGED_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("fav.created_list_paged")
            .await
    }

    /// 更新收藏夹排序。
    ///
    /// 与 PiliPlus `FavHttp.sortFavFolder` 一致，参数以 form 形式提交并携带
    /// APP 签名。
    pub async fn sort_folders(&self, params: FavFolderSortParams) -> BpiResult<()> {
        self.client
            .post(FOLDER_SORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("fav.sort_folders")
            .await
            .map(|_| ())
    }

    /// 更新收藏夹内容排序。
    ///
    /// 与 PiliPlus `FavHttp.sortFav` 一致，参数以 form 形式提交并携带
    /// APP 签名。
    pub async fn sort_resources(&self, params: FavResourceSortParams) -> BpiResult<()> {
        self.client
            .post(RESOURCE_SORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("fav.sort_resources")
            .await
            .map(|_| ())
    }

    /// 订阅他人的收藏夹。
    pub async fn subscribe_folder(&self, params: FavFolderSubscribeParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FOLDER_FAV_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.subscribe_folder")
            .await
            .map(|_| ())
    }

    /// 取消订阅他人的收藏夹。
    pub async fn unsubscribe_folder(&self, params: FavFolderSubscribeParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FOLDER_UNFAV_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.unsubscribe_folder")
            .await
            .map(|_| ())
    }

    /// 订阅视频合集。
    pub async fn subscribe_season(&self, params: FavSeasonSubscribeParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SEASON_FAV_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.subscribe_season")
            .await
            .map(|_| ())
    }

    /// 取消订阅视频合集。
    pub async fn unsubscribe_season(&self, params: FavSeasonSubscribeParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SEASON_UNFAV_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.unsubscribe_season")
            .await
            .map(|_| ())
    }

    /// 批量选择收藏夹收藏或取消收藏视频。
    pub async fn batch_deal(&self, params: FavBatchDealParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(RESOURCE_BATCH_DEAL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.batch_deal")
            .await
            .map(|_| ())
    }

    /// 从所有收藏夹移除某个视频。
    pub async fn unfav_all(&self, params: FavUnfavAllParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(RESOURCE_UNFAV_ALL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("fav.unfav_all")
            .await
            .map(|_| ())
    }

    /// 获取已订阅合集的内容明细。
    pub async fn season_list(&self, params: FavSeasonListParams) -> BpiResult<FavSeasonList> {
        self.client
            .get(SEASON_LIST_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("fav.season_list")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    fn media_id() -> BpiResult<MediaId> {
        MediaId::new(1001)
    }

    fn season_id() -> BpiResult<SeasonId> {
        SeasonId::new(2002)
    }

    #[test]
    fn folder_subscribe_params_serialize_media_id() -> BpiResult<()> {
        let params = FavFolderSubscribeParams::new(media_id()?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("media_id", "1001".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn season_subscribe_params_include_web_platform() -> BpiResult<()> {
        let params = FavSeasonSubscribeParams::new(season_id()?);

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("platform", "web".to_string()),
                ("season_id", "2002".to_string()),
                ("csrf", "csrf-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn batch_deal_params_format_resources_with_type() -> BpiResult<()> {
        let params = FavBatchDealParams::new(12345, ["1001"], Vec::<String>::new())?;

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("resources", "12345:2".to_string()))
        );
        Ok(())
    }

    #[test]
    fn batch_deal_params_reject_empty_lists() {
        assert!(FavBatchDealParams::new(1, Vec::<String>::new(), Vec::<String>::new()).is_err());
    }

    #[test]
    fn unfav_all_params_reject_zero_rid() {
        assert!(FavUnfavAllParams::new(0).is_err());
    }

    #[test]
    fn season_list_params_reject_zero_page() -> BpiResult<()> {
        assert!(FavSeasonListParams::new(season_id()?).page(0, 20).is_err());
        Ok(())
    }

    #[test]
    fn season_list_envelope_keeps_raw_items() -> BpiResult<()> {
        let payload = ApiEnvelope::<FavSeasonList>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"info":{"id":2002},"medias":[{"id":1}]}}"#,
        )?
        .into_payload()?;

        assert!(payload.info.is_some());
        assert_eq!(payload.medias.map(|medias| medias.len()), Some(1));
        Ok(())
    }

    #[test]
    fn fav_subscribe_endpoints_match_documented_urls() {
        assert_eq!(
            FOLDER_FAV_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/folder/fav"
        );
        assert_eq!(
            FOLDER_UNFAV_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/folder/unfav"
        );
        assert_eq!(
            SEASON_FAV_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/season/fav"
        );
        assert_eq!(
            SEASON_UNFAV_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/season/unfav"
        );
        assert_eq!(
            RESOURCE_BATCH_DEAL_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/resource/batch-deal"
        );
        assert_eq!(
            RESOURCE_UNFAV_ALL_ENDPOINT,
            "https://api.bilibili.com/x/v3/fav/resource/unfav-all"
        );
        assert_eq!(
            SEASON_LIST_ENDPOINT,
            "https://api.bilibili.com/x/space/fav/season/list"
        );
    }

    #[test]
    fn folder_sort_params_reject_blank_csrf() -> BpiResult<()> {
        assert!(
            FavFolderSortParams::new(
                [1, 2],
                " ",
                AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")?,
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn folder_sort_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = FavFolderSortParams::new_signed([1, 2], "csrf-token", &signer, ts)?;
        let expected = signer.sign_at(
            params
                .form_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }

    #[test]
    fn resource_sort_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = FavResourceSortParams::new_signed(
            media_id()?,
            ["1:2", "3:2"],
            "csrf-token",
            &signer,
            ts,
        )?;
        let expected = signer.sign_at(
            params
                .form_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.app_sign.appkey, signer.appkey());
        assert_eq!(params.app_sign.ts, ts);
        assert_eq!(params.app_sign.sign, expected);
        Ok(())
    }
}
