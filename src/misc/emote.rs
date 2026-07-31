//! 表情包查询与管理接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/emote)

use serde::{Deserialize, Serialize};

use crate::misc::MiscClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SETTING_PANEL_ENDPOINT: &str = "https://api.bilibili.com/x/emote/setting/panel";
const USER_PANEL_ENDPOINT: &str = "https://api.bilibili.com/x/emote/user/panel/web";
const PACKAGE_ENDPOINT: &str = "https://api.bilibili.com/x/emote/package";
const PACKAGE_ADD_ENDPOINT: &str = "https://api.bilibili.com/x/emote/package/add";
const PACKAGE_REMOVE_ENDPOINT: &str = "https://api.bilibili.com/x/emote/package/remove";

/// 表情使用场景。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmoteBusiness {
    /// 评论区。
    Reply,
    /// 动态。
    Dynamic,
}

impl EmoteBusiness {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::Dynamic => "dynamic",
        }
    }
}

/// 单个表情。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmoteItem {
    /// 表情 ID。
    pub id: u64,
    /// 表情所属包 ID。
    #[serde(default)]
    pub package_id: u64,
    /// 表情文本，例如 `[妙]`。
    #[serde(default)]
    pub text: String,
    /// 表情图片 URL。
    #[serde(default)]
    pub url: String,
    /// 表情类型。
    #[serde(default, rename = "type")]
    pub kind: i32,
}

/// 表情包。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmotePackage {
    /// 表情包 ID。
    pub id: u64,
    /// 表情包名称。
    #[serde(default)]
    pub text: String,
    /// 表情包图标 URL。
    #[serde(default)]
    pub url: String,
    /// 表情包类型。
    #[serde(default, rename = "type")]
    pub kind: i32,
    /// 包内表情列表。
    #[serde(default)]
    pub emote: Option<Vec<EmoteItem>>,
}

/// `/x/emote/setting/panel` 与 `/x/emote/user/panel/web` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmotePanel {
    /// 表情包列表。
    #[serde(default)]
    pub packages: Option<Vec<EmotePackage>>,
}

/// `/x/emote/package` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmotePackageDetail {
    /// 表情包列表。
    #[serde(default)]
    pub packages: Option<Vec<EmotePackage>>,
}

/// 表情场景参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmotePanelParams {
    business: EmoteBusiness,
}

impl EmotePanelParams {
    /// 使用使用场景创建参数。
    pub fn new(business: EmoteBusiness) -> Self {
        Self { business }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("business", self.business.as_query_value().to_string())]
    }
}

/// `/x/emote/package` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmotePackageParams {
    business: EmoteBusiness,
    ids: Vec<u64>,
}

impl EmotePackageParams {
    /// 使用使用场景与表情包 ID 列表创建参数。
    ///
    /// # Errors
    ///
    /// ID 列表为空或包含 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(business: EmoteBusiness, ids: impl IntoIterator<Item = u64>) -> BpiResult<Self> {
        let ids: Vec<u64> = ids.into_iter().collect();
        if ids.is_empty() || ids.contains(&0) {
            return Err(BpiError::invalid_parameter(
                "ids",
                "at least one non-zero package id is required",
            ));
        }

        Ok(Self { business, ids })
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("business", self.business.as_query_value().to_string()),
            (
                "ids",
                self.ids
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        ]
    }
}

/// 表情包添加或移除的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmotePackageMutationParams {
    business: EmoteBusiness,
    package_id: u64,
}

impl EmotePackageMutationParams {
    /// 使用使用场景与表情包 ID 创建参数。
    ///
    /// # Errors
    ///
    /// ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(business: EmoteBusiness, package_id: u64) -> BpiResult<Self> {
        if package_id == 0 {
            return Err(BpiError::invalid_parameter(
                "package_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            business,
            package_id,
        })
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("package_id", self.package_id.to_string()),
            ("business", self.business.as_query_value().to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> MiscClient<'a> {
    /// 获取全部可用表情包列表。
    pub async fn emote_all_packages(&self, params: EmotePanelParams) -> BpiResult<EmotePanel> {
        self.client
            .get(SETTING_PANEL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("misc.emote_all_packages")
            .await
    }

    /// 获取当前账号的表情列表。
    pub async fn emote_my_packages(&self, params: EmotePanelParams) -> BpiResult<EmotePanel> {
        self.client
            .get(USER_PANEL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("misc.emote_my_packages")
            .await
    }

    /// 获取指定表情包的明细。
    pub async fn emote_package(&self, params: EmotePackageParams) -> BpiResult<EmotePackageDetail> {
        self.client
            .get(PACKAGE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("misc.emote_package")
            .await
    }

    /// 添加表情包，只能添加有会员权限或已购买的表情包。
    pub async fn emote_package_add(&self, params: EmotePackageMutationParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(PACKAGE_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("misc.emote_package_add")
            .await
            .map(|_| ())
    }

    /// 移除表情包。
    pub async fn emote_package_remove(&self, params: EmotePackageMutationParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(PACKAGE_REMOVE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("misc.emote_package_remove")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn panel_params_serialize_business() {
        assert_eq!(
            EmotePanelParams::new(EmoteBusiness::Reply).query_pairs(),
            vec![("business", "reply".to_string())]
        );
    }

    #[test]
    fn package_params_join_ids() -> BpiResult<()> {
        let params = EmotePackageParams::new(EmoteBusiness::Dynamic, [1, 2, 3])?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("business", "dynamic".to_string()),
                ("ids", "1,2,3".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn package_params_reject_empty_ids() {
        assert!(EmotePackageParams::new(EmoteBusiness::Reply, []).is_err());
    }

    #[test]
    fn mutation_params_reject_zero_id() {
        assert!(EmotePackageMutationParams::new(EmoteBusiness::Reply, 0).is_err());
    }

    #[test]
    fn panel_envelope_decodes_packages() -> BpiResult<()> {
        let payload = ApiEnvelope::<EmotePanel>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"packages":[{"id":1,"text":"pack","url":"","type":1,"emote":[{"id":10,"package_id":1,"text":"[x]","url":"","type":1}]}]}}"#,
        )?
        .into_payload()?;

        let packages = payload.packages.ok_or(BpiError::MissingData)?;
        assert_eq!(packages.len(), 1);
        assert_eq!(
            packages[0].emote.as_ref().map(|emotes| emotes.len()),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn emote_endpoints_match_documented_urls() {
        assert_eq!(
            SETTING_PANEL_ENDPOINT,
            "https://api.bilibili.com/x/emote/setting/panel"
        );
        assert_eq!(
            USER_PANEL_ENDPOINT,
            "https://api.bilibili.com/x/emote/user/panel/web"
        );
        assert_eq!(PACKAGE_ENDPOINT, "https://api.bilibili.com/x/emote/package");
        assert_eq!(
            PACKAGE_ADD_ENDPOINT,
            "https://api.bilibili.com/x/emote/package/add"
        );
        assert_eq!(
            PACKAGE_REMOVE_ENDPOINT,
            "https://api.bilibili.com/x/emote/package/remove"
        );
    }
}
