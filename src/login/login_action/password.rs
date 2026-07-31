//! 密码登录(不建议使用)
//!
//! [查看 API 文档](https://github.com/Yuelioi/bilibili-API-collect/tree/cfc5fddcc8a94b74d91970bb5b4eaeb349addc47/docs/login/login_action/password.md)
//!
//! SDK 只提供获取公钥盐值与提交登录表单两个基础接口。
//! RSA 加密 `hash + 密码`、极验验证码流程都由调用方完成，
//! 与二维码登录的职责划分一致。

use serde::{Deserialize, Serialize};

use crate::login::LoginClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const WEB_KEY_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-login/web/key";
const WEB_LOGIN_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-login/web/login";
const COUNTRY_LIST_ENDPOINT: &str = "https://passport.bilibili.com/web/generic/country/list";

/// `/x/passport-login/web/key` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginWebKey {
    /// 密码盐值，需要拼在明文密码前再做 RSA 加密。
    pub hash: String,
    /// PEM 格式的 RSA 公钥。
    pub key: String,
}

/// `/x/passport-login/web/login` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginWebPasswordData {
    /// 登录状态，`0` 表示成功。
    #[serde(default)]
    pub status: i32,
    /// 状态说明。
    #[serde(default)]
    pub message: String,
    /// 登录时间戳。
    #[serde(default)]
    pub timestamp: i64,
    /// 持久化刷新口令，配合 Cookie 刷新链路使用。
    #[serde(default)]
    pub refresh_token: String,
    /// 游戏分站跨域登录 URL。
    #[serde(default)]
    pub url: String,
}

/// 国家或地区区号条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginCountryEntry {
    /// 国际代码值。
    pub id: u32,
    /// 国家或地区名。
    #[serde(default)]
    pub cname: String,
    /// 区号。
    #[serde(default)]
    pub country_id: String,
}

/// `/web/generic/country/list` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginCountryList {
    /// 常用国家与地区。
    #[serde(default)]
    pub common: Vec<LoginCountryEntry>,
    /// 其他国家与地区。
    #[serde(default)]
    pub others: Vec<LoginCountryEntry>,
}

/// `/x/passport-login/web/login` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginPasswordParams {
    username: String,
    encrypted_password: String,
    token: String,
    challenge: String,
    validate: String,
    seccode: String,
    keep: bool,
    source: String,
}

impl LoginPasswordParams {
    /// 创建密码登录参数。
    ///
    /// `encrypted_password` 是 `盐值 + 明文密码` 经 [`LoginWebKey::key`]
    /// RSA 加密后再 Base64 编码的结果；
    /// `token`、`challenge`、`validate` 来自极验验证流程，`seccode` 通常为
    /// `validate + "|jordan"`。
    ///
    /// # Errors
    ///
    /// 任一必填字段为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        username: impl Into<String>,
        encrypted_password: impl Into<String>,
        token: impl Into<String>,
        challenge: impl Into<String>,
        validate: impl Into<String>,
        seccode: impl Into<String>,
    ) -> BpiResult<Self> {
        let params = Self {
            username: username.into(),
            encrypted_password: encrypted_password.into(),
            token: token.into(),
            challenge: challenge.into(),
            validate: validate.into(),
            seccode: seccode.into(),
            keep: false,
            source: "main_web".to_string(),
        };
        params.validate_fields()?;
        Ok(params)
    }

    /// 设置是否保持登录。
    pub fn keep(mut self, keep: bool) -> Self {
        self.keep = keep;
        self
    }

    /// 覆盖登录来源标记，默认 `main_web`。
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = source.into();
        self
    }

    fn validate_fields(&self) -> BpiResult<()> {
        for (field, value) in [
            ("username", &self.username),
            ("password", &self.encrypted_password),
            ("token", &self.token),
            ("challenge", &self.challenge),
            ("validate", &self.validate),
            ("seccode", &self.seccode),
        ] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }

        Ok(())
    }

    pub(crate) fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("username", self.username.clone()),
            ("password", self.encrypted_password.clone()),
            ("keep", u8::from(self.keep).to_string()),
            ("token", self.token.clone()),
            ("challenge", self.challenge.clone()),
            ("validate", self.validate.clone()),
            ("seccode", self.seccode.clone()),
            ("go_url", "https://www.bilibili.com".to_string()),
            ("source", self.source.clone()),
        ]
    }
}

impl<'a> LoginClient<'a> {
    /// 获取密码登录用的 RSA 公钥与盐值。
    pub async fn web_key(&self) -> BpiResult<LoginWebKey> {
        self.client
            .get(WEB_KEY_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.web_key")
            .await
    }

    /// 提交密码登录表单。
    ///
    /// 成功后 Cookie 已写入客户端 cookie jar，返回值中的
    /// `refresh_token` 供 Cookie 刷新链路使用。
    pub async fn login_with_password(
        &self,
        params: LoginPasswordParams,
    ) -> BpiResult<LoginWebPasswordData> {
        self.client
            .post(WEB_LOGIN_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.login_with_password")
            .await
    }

    /// 获取国家与地区区号列表。
    pub async fn country_list(&self) -> BpiResult<LoginCountryList> {
        self.client
            .get(COUNTRY_LIST_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.country_list")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    fn valid_params() -> BpiResult<LoginPasswordParams> {
        LoginPasswordParams::new(
            "user@example.invalid",
            "base64-encrypted",
            "geetest-token",
            "geetest-challenge",
            "geetest-validate",
            "geetest-validate|jordan",
        )
    }

    #[test]
    fn password_params_serialize_documented_form_order() -> BpiResult<()> {
        let form = valid_params()?.form_pairs();

        assert_eq!(
            form,
            vec![
                ("username", "user@example.invalid".to_string()),
                ("password", "base64-encrypted".to_string()),
                ("keep", "0".to_string()),
                ("token", "geetest-token".to_string()),
                ("challenge", "geetest-challenge".to_string()),
                ("validate", "geetest-validate".to_string()),
                ("seccode", "geetest-validate|jordan".to_string()),
                ("go_url", "https://www.bilibili.com".to_string()),
                ("source", "main_web".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn password_params_keep_flag_serializes_as_one() -> BpiResult<()> {
        let form = valid_params()?.keep(true).form_pairs();

        assert!(form.contains(&("keep", "1".to_string())));
        Ok(())
    }

    #[test]
    fn password_params_reject_empty_username() {
        let err = LoginPasswordParams::new("", "p", "t", "c", "v", "s").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "username",
                ..
            }
        ));
    }

    #[test]
    fn web_key_envelope_decodes_hash_and_key() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginWebKey>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"hash":"salt","key":"-----BEGIN PUBLIC KEY-----\nMA==\n-----END PUBLIC KEY-----\n"}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.hash, "salt");
        assert!(payload.key.starts_with("-----BEGIN PUBLIC KEY-----"));
        Ok(())
    }

    #[test]
    fn password_login_envelope_decodes_refresh_token() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginWebPasswordData>::from_slice(
            br#"{"code":0,"message":"0","data":{"status":0,"message":"","timestamp":1700000000,"refresh_token":"token","url":""}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.status, 0);
        assert_eq!(payload.refresh_token, "token");
        Ok(())
    }

    #[test]
    fn country_list_envelope_decodes_groups() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginCountryList>::from_slice(
            r#"{"code":0,"data":{"common":[{"id":1,"cname":"中国大陆","country_id":"86"}],"others":[]}}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.common.len(), 1);
        assert_eq!(payload.common[0].country_id, "86");
        Ok(())
    }

    #[test]
    fn password_login_endpoints_match_documented_urls() {
        assert_eq!(
            WEB_KEY_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/web/key"
        );
        assert_eq!(
            WEB_LOGIN_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/web/login"
        );
        assert_eq!(
            COUNTRY_LIST_ENDPOINT,
            "https://passport.bilibili.com/web/generic/country/list"
        );
    }
}
