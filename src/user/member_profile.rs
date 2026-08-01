//! 个人资料修改（APP 端）接口
//!
//! 参考 PiliPlus `MemberProfileView._update` 的实际调用参数。该接口位于
//! `api.bilibili.com/x/member/app`，使用 android_hd 公共参数与 HD 版
//! `statistics`，`access_key` 必填且参与签名。

use crate::login::login_action::app_sms::{APP_STATISTICS, AppSignParams};
use crate::sign::app::AppSigner;
use crate::user::UserClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

/// APP 个人资料更新的端点前缀（`/x/member/app/{type}/update`）。
const MEMBER_UPDATE_BASE: &str = "https://api.bilibili.com/x/member/app/";

/// 可修改的个人资料类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemberProfileKind {
    /// 昵称。
    Uname,
    /// 个性签名。
    Sign,
    /// 性别（0 保密 / 1 男 / 2 女）。
    Sex,
    /// 生日（`YYYY-MM-DD`）。
    Birthday,
}

impl MemberProfileKind {
    /// URL 路径中的类型段。
    fn endpoint_segment(self) -> &'static str {
        match self {
            Self::Uname => "uname",
            Self::Sign => "sign",
            Self::Sex => "sex",
            Self::Birthday => "birthday",
        }
    }

    /// 请求体中的字段名。
    ///
    /// 与 PiliPlus `MemberProfileView._update` 一致：签名使用 `user_sign`
    /// 而非 `sign`。
    fn field_name(self) -> &'static str {
        match self {
            Self::Uname => "uname",
            Self::Sign => "user_sign",
            Self::Sex => "sex",
            Self::Birthday => "birthday",
        }
    }
}

/// APP 端个人资料更新参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberProfileUpdateParams {
    kind: MemberProfileKind,
    value: String,
    access_key: String,
    app_sign: AppSignParams,
}

impl MemberProfileUpdateParams {
    /// 使用类型、新值与 APP 签名创建参数。
    ///
    /// # Errors
    ///
    /// `value` 或 `access_key` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        kind: MemberProfileKind,
        value: impl Into<String>,
        access_key: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let value = value.into();
        let access_key = access_key.into();

        for (field, value) in [("value", &value), ("access_key", &access_key)] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }

        Ok(Self {
            kind,
            value,
            access_key,
            app_sign,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段不会反映到签名上。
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
        kind: MemberProfileKind,
        value: impl Into<String>,
        access_key: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            kind,
            value,
            access_key,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("access_key", self.access_key.clone()),
            ("build", "2001100".to_string()),
            ("c_locale", "zh_CN".to_string()),
            ("channel", "master".to_string()),
            ("mobi_app", "android_hd".to_string()),
            ("platform", "android".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            (self.kind.field_name(), self.value.clone()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
}

impl<'a> UserClient<'a> {
    /// 修改个人资料（昵称 / 签名 / 性别 / 生日），自动生成 APP 签名。
    ///
    /// 与 PiliPlus `MemberProfileView._update` 一致，使用 android_hd 公共参数，
    /// `access_key` 必填。
    pub async fn update_profile_app(&self, params: MemberProfileUpdateParams) -> BpiResult<()> {
        self.client
            .post(&format!(
                "{}{}/update",
                MEMBER_UPDATE_BASE,
                params.kind.endpoint_segment()
            ))
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_optional_payload::<serde_json::Value>("user.update_profile_app")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_profile_kind_maps_field_names() {
        assert_eq!(MemberProfileKind::Uname.field_name(), "uname");
        assert_eq!(MemberProfileKind::Sign.field_name(), "user_sign");
        assert_eq!(MemberProfileKind::Sex.field_name(), "sex");
        assert_eq!(MemberProfileKind::Birthday.field_name(), "birthday");
    }

    #[test]
    fn member_profile_params_reject_blank_value_or_access_key() -> BpiResult<()> {
        let app_sign = AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")?;

        assert!(MemberProfileUpdateParams::new(
            MemberProfileKind::Uname,
            " ",
            "ak",
            app_sign.clone(),
        )
        .is_err());
        assert!(MemberProfileUpdateParams::new(
            MemberProfileKind::Uname,
            "name",
            "",
            app_sign,
        )
        .is_err());
        Ok(())
    }

    #[test]
    fn member_profile_params_include_hd_defaults() -> BpiResult<()> {
        let params = MemberProfileUpdateParams::new(
            MemberProfileKind::Sign,
            "new sign",
            "ak",
            AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")?,
        )?;
        let pairs = params.form_pairs();

        assert!(pairs.contains(&("mobi_app", "android_hd".to_string())));
        assert!(pairs.contains(&("build", "2001100".to_string())));
        assert!(pairs.contains(&("statistics", APP_STATISTICS.to_string())));
        assert!(pairs.contains(&("user_sign", "new sign".to_string())));
        assert!(pairs.contains(&("access_key", "ak".to_string())));
        Ok(())
    }

    #[test]
    fn member_profile_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = MemberProfileUpdateParams::new_signed(
            MemberProfileKind::Uname,
            "name",
            "ak",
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
