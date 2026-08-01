//! 空间隐私设置、最近投币/点赞视频与用户举报接口
//!
//! 参考 PiliPlus `UserHttp.spaceSetting` / `MemberHttp.reportMember` 等实际调用参数。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::Mid;
use crate::sign::app::AppSigner;
use crate::user::UserClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SPACE_SETTING_ENDPOINT: &str = "https://api.bilibili.com/x/space/setting/app";
const SPACE_PRIVACY_MODIFY_ENDPOINT: &str = "https://api.bilibili.com/x/space/privacy/batch/modify";
const RECENT_COIN_VIDEO_ENDPOINT: &str = "https://api.bilibili.com/x/space/coin/video";
const RECENT_LIKE_VIDEO_ENDPOINT: &str = "https://api.bilibili.com/x/space/like/video";
const FOLLOWED_UPPER_ENDPOINT: &str =
    "https://api.bilibili.com/x/relation/followings/followed_upper";
const RELATION_QUERY_ENDPOINT: &str = "https://api.bilibili.com/x/relation";
const REPORT_MEMBER_ENDPOINT: &str = "https://space.bilibili.com/ajax/report/add";
const UP_REALNAME_ENDPOINT: &str = "https://api.bilibili.com/x/member/app/up/realname";
const FACE_UPDATE_ENDPOINT: &str = "https://api.bilibili.com/x/member/web/face/update";
const MEMBER_UPDATE_ENDPOINT: &str = "https://api.bilibili.com/x/member/web/update";

/// `/x/space/setting/app` 返回的载荷。
///
/// 隐私项集合随版本变化，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserSpacePrivacySetting {
    /// 隐私开关项。
    #[serde(default)]
    pub privacy: Option<serde_json::Value>,
    /// 展示项开关。
    #[serde(default)]
    pub show: Option<serde_json::Value>,
}

/// `/x/relation` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserRelationDetail {
    /// 与目标用户的关系。
    #[serde(default)]
    pub relation: Option<serde_json::Value>,
    /// 目标用户与当前账号的关系。
    #[serde(default)]
    pub be_relation: Option<serde_json::Value>,
}

/// `/x/space/privacy/batch/modify` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserSpacePrivacyModifyParams {
    entries: BTreeMap<String, i32>,
}

impl UserSpacePrivacyModifyParams {
    /// 使用隐私项开关键值对创建参数。
    ///
    /// 键名来自 [`UserSpacePrivacySetting`] 中各项的标识。
    ///
    /// # Errors
    ///
    /// 键值对为空或键名为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(entries: impl IntoIterator<Item = (impl Into<String>, i32)>) -> BpiResult<Self> {
        let entries: BTreeMap<String, i32> = entries
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect();

        if entries.is_empty() {
            return Err(BpiError::invalid_parameter(
                "entries",
                "at least one privacy entry is required",
            ));
        }
        if entries.keys().any(|key| key.trim().is_empty()) {
            return Err(BpiError::invalid_parameter(
                "entries",
                "privacy key must not be empty",
            ));
        }

        Ok(Self { entries })
    }

    fn form_pairs(&self) -> Vec<(String, String)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.clone(), value.to_string()))
            .collect()
    }
}

/// 最近投币或点赞视频的查询参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserRecentVideoParams {
    mid: Mid,
}

impl UserRecentVideoParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(mid: Mid) -> Self {
        Self { mid }
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("vmid", self.mid.to_string())]
    }
}

/// `/x/relation` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserRelationQueryParams {
    fid: Mid,
}

impl UserRelationQueryParams {
    /// 使用目标用户 mid 创建参数。
    pub fn new(fid: Mid) -> Self {
        Self { fid }
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("fid", self.fid.to_string())]
    }
}

/// `/ajax/report/add` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserReportParams {
    mid: Mid,
    reason: String,
    reason_v2: Option<u32>,
}

impl UserReportParams {
    /// 创建用户举报参数。
    ///
    /// # Errors
    ///
    /// 举报理由为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(mid: Mid, reason: impl Into<String>) -> BpiResult<Self> {
        let reason = reason.into();
        if reason.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "reason",
                "reason must not be empty",
            ));
        }

        Ok(Self {
            mid,
            reason,
            reason_v2: None,
        })
    }

    /// 指定 v2 举报理由类型。
    pub fn reason_v2(mut self, reason_v2: u32) -> Self {
        self.reason_v2 = Some(reason_v2);
        self
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("mid", self.mid.to_string()),
            ("reason", self.reason.clone()),
        ];
        if let Some(reason_v2) = self.reason_v2 {
            pairs.push(("reason_v2", reason_v2.to_string()));
        }
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }
}

impl<'a> UserClient<'a> {
    /// 查询当前账号的空间隐私设置。
    pub async fn space_privacy_setting(
        &self,
        params: UserRecentVideoParams,
    ) -> BpiResult<UserSpacePrivacySetting> {
        self.client
            .get(SPACE_SETTING_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("mid", params.mid.to_string())])
            .send_bpi_payload("user.space_privacy_setting")
            .await
    }

    /// 批量修改空间隐私设置。
    pub async fn modify_space_privacy(
        &self,
        params: UserSpacePrivacyModifyParams,
    ) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SPACE_PRIVACY_MODIFY_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .form(&params.form_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("user.modify_space_privacy")
            .await
            .map(|_| ())
    }

    /// 查询用户最近投币的视频。
    pub async fn recent_coin_videos(
        &self,
        params: UserRecentVideoParams,
    ) -> BpiResult<Vec<serde_json::Value>> {
        self.client
            .get(RECENT_COIN_VIDEO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.recent_coin_videos")
            .await
    }

    /// 查询用户最近点赞的视频。
    pub async fn recent_like_videos(
        &self,
        params: UserRecentVideoParams,
    ) -> BpiResult<Vec<serde_json::Value>> {
        self.client
            .get(RECENT_LIKE_VIDEO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.recent_like_videos")
            .await
    }

    /// 查询关注的 UP 中有哪些也关注了目标用户。
    pub async fn followed_uppers(
        &self,
        params: UserRelationQueryParams,
    ) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;

        self.client
            .get(FOLLOWED_UPPER_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("vmid", params.fid.to_string()),
                ("csrf", csrf),
                ("ps", "20".to_string()),
                ("pn", "1".to_string()),
            ])
            .send_bpi_payload("user.followed_uppers")
            .await
    }

    /// 查询与目标用户的关注关系。
    pub async fn relation_detail(
        &self,
        params: UserRelationQueryParams,
    ) -> BpiResult<UserRelationDetail> {
        self.client
            .get(RELATION_QUERY_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("user.relation_detail")
            .await
    }

    /// 举报用户。
    ///
    /// 该 endpoint 返回非标准结构，成功时以 `status == true` 表示。
    pub async fn report_member(&self, params: UserReportParams) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;
        let bytes = self
            .client
            .post(REPORT_MEMBER_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_request("user.report_member")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 查询 UP 主的实名认证信息（需 APP access_key 与 APP 签名）。
    pub async fn up_realname(
        &self,
        up_mid: u64,
        access_key: &str,
        appkey: &str,
        ts: u64,
        sign: &str,
    ) -> BpiResult<serde_json::Value> {
        if up_mid == 0 {
            return Err(BpiError::invalid_parameter("up_mid", "id must be non-zero"));
        }
        if access_key.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "access_key",
                "value must not be empty",
            ));
        }
        if appkey.trim().is_empty() || sign.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "app_sign",
                "appkey and sign must not be empty",
            ));
        }

        self.client
            .get(UP_REALNAME_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("access_key", access_key),
                ("up_mid", &up_mid.to_string()),
                ("appkey", appkey),
                ("ts", &ts.to_string()),
                ("sign", sign),
            ])
            .send_bpi_payload("user.up_realname")
            .await
    }

    /// 查询 UP 主的实名认证信息，自动生成 APP 签名。
    ///
    /// 等价于 [`Self::up_realname`]，签名由本方法基于 `access_key` 与
    /// `up_mid` 调用 [`AppSigner`] 生成。
    pub async fn up_realname_signed(
        &self,
        up_mid: u64,
        access_key: &str,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<serde_json::Value> {
        let base = [
            ("access_key", access_key.to_string()),
            ("up_mid", up_mid.to_string()),
        ];
        let sign = signer.sign_at(base, ts)?;
        self.up_realname(up_mid, access_key, signer.appkey(), ts, &sign)
            .await
    }

    /// 修改当前账号的个人信息。
    ///
    /// 支持修改昵称、签名、性别等，传入的字段才会被更新。
    pub async fn update_profile(&self, fields: &[(&'static str, String)]) -> BpiResult<()> {
        if fields.is_empty() {
            return Err(BpiError::invalid_parameter(
                "fields",
                "at least one field is required",
            ));
        }
        let csrf = self.client.csrf()?;

        let mut pairs: Vec<(&'static str, String)> = Vec::new();
        pairs.extend(fields.iter().map(|(key, value)| (*key, value.clone())));
        pairs.push(("csrf", csrf));

        self.client
            .post(MEMBER_UPDATE_ENDPOINT)
            .with_bilibili_headers()
            .form(&pairs)
            .send_bpi_optional_payload::<serde_json::Value>("user.update_profile")
            .await
            .map(|_| ())
    }

    /// 修改当前账号的头像。
    ///
    /// `face_bytes` 是头像图片内容（不支持 GIF），
    /// `file_name` 是上传文件名（如 `avatar.png`）。
    pub async fn update_face(
        &self,
        file_name: impl Into<String>,
        face_bytes: Vec<u8>,
    ) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let part = reqwest::multipart::Part::bytes(face_bytes).file_name(file_name.into());
        let form = reqwest::multipart::Form::new()
            .part("face", part)
            .text("dopost", "save")
            .text("DisplayRank", "10000");

        self.client
            .post(FACE_UPDATE_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .multipart(form)
            .send_bpi_optional_payload::<serde_json::Value>("user.update_face")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mid() -> BpiResult<Mid> {
        Mid::new(1001)
    }

    #[test]
    fn privacy_modify_params_reject_empty_entries() {
        assert!(UserSpacePrivacyModifyParams::new(Vec::<(String, i32)>::new()).is_err());
    }

    #[test]
    fn privacy_modify_params_serialize_sorted_entries() -> BpiResult<()> {
        let params = UserSpacePrivacyModifyParams::new([("bangumi", 1), ("audio", 0)])?;

        assert_eq!(
            params.form_pairs(),
            vec![
                ("audio".to_string(), "0".to_string()),
                ("bangumi".to_string(), "1".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn recent_video_params_use_vmid_key() -> BpiResult<()> {
        assert_eq!(
            UserRecentVideoParams::new(mid()?).query_pairs(),
            vec![("vmid", "1001".to_string())]
        );
        Ok(())
    }

    #[test]
    fn report_params_reject_blank_reason() -> BpiResult<()> {
        assert!(UserReportParams::new(mid()?, "  ").is_err());
        Ok(())
    }

    #[test]
    fn report_params_include_reason_v2_when_set() -> BpiResult<()> {
        let params = UserReportParams::new(mid()?, "spam")?.reason_v2(3);

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("reason_v2", "3".to_string()))
        );
        Ok(())
    }

    #[test]
    fn space_setting_endpoints_match_documented_urls() {
        assert_eq!(
            SPACE_SETTING_ENDPOINT,
            "https://api.bilibili.com/x/space/setting/app"
        );
        assert_eq!(
            SPACE_PRIVACY_MODIFY_ENDPOINT,
            "https://api.bilibili.com/x/space/privacy/batch/modify"
        );
        assert_eq!(
            RECENT_COIN_VIDEO_ENDPOINT,
            "https://api.bilibili.com/x/space/coin/video"
        );
        assert_eq!(
            FOLLOWED_UPPER_ENDPOINT,
            "https://api.bilibili.com/x/relation/followings/followed_upper"
        );
        assert_eq!(
            REPORT_MEMBER_ENDPOINT,
            "https://space.bilibili.com/ajax/report/add"
        );
    }
}
