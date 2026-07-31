//! TV 端扫码、安全中心与登录设备接口
//!
//! 参考 PiliPlus `Api.getTVCode` / `Api.qrcodePoll` / `Api.loginDevices` /
//! `Api.safeCenterGetInfo` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::login::LoginClient;
use crate::login::login_action::app_sms::validate_app_sign;
use crate::{BilibiliRequest, BpiError, BpiResult};

const TV_QR_AUTH_CODE_ENDPOINT: &str =
    "https://passport.bilibili.com/x/passport-tv-login/qrcode/auth_code";
const TV_QR_POLL_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-tv-login/qrcode/poll";
const SAFE_CENTER_INFO_ENDPOINT: &str = "https://passport.bilibili.com/x/safecenter/user/info";
const LOGIN_DEVICES_ENDPOINT: &str =
    "https://passport.bilibili.com/x/safecenter/user_login_devices";
const PRE_CAPTURE_ENDPOINT: &str = "https://passport.bilibili.com/x/safecenter/captcha/pre";
const SAFE_CENTER_SMS_SEND_ENDPOINT: &str =
    "https://passport.bilibili.com/x/safecenter/common/sms/send";
const SAFE_CENTER_SMS_VERIFY_ENDPOINT: &str =
    "https://passport.bilibili.com/x/safecenter/login/tel/verify";

/// `/x/passport-tv-login/qrcode/auth_code` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginTvQrCode {
    /// 二维码内容 URL。
    #[serde(default)]
    pub url: String,
    /// 扫码秘钥，用于轮询。
    pub auth_code: String,
}

/// `/x/passport-tv-login/qrcode/poll` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginTvQrPollData {
    /// APP 端访问令牌。
    #[serde(default)]
    pub access_token: String,
    /// APP 端刷新令牌。
    #[serde(default)]
    pub refresh_token: String,
    /// 令牌有效期，单位为秒。
    #[serde(default)]
    pub expires_in: i64,
    /// 登录用户 mid。
    #[serde(default)]
    pub mid: u64,
    /// Cookie 信息。
    #[serde(default)]
    pub cookie_info: Option<serde_json::Value>,
}

/// `/x/safecenter/user/info` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LoginSafeCenterInfo {
    /// 账号信息（脱敏手机号等）。
    #[serde(default)]
    pub account_info: Option<serde_json::Value>,
}

/// `/x/safecenter/user_login_devices` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LoginDeviceList {
    /// 登录设备列表。
    #[serde(default)]
    pub devices: Option<Vec<serde_json::Value>>,
}

/// 风控短信发送的参数。
///
/// 密码登录提示风控时使用：先 [`LoginClient::safe_center_info`] 获取账号信息，
/// 必要时 [`LoginClient::pre_capture`] 获取人机验证，再发送短信。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeCenterSmsCodeParams {
    tmp_code: String,
    appkey: String,
    ts: u64,
    sign: String,
    gee_challenge: Option<String>,
    gee_seccode: Option<String>,
    gee_validate: Option<String>,
    recaptcha_token: Option<String>,
}

impl SafeCenterSmsCodeParams {
    /// 创建风控短信发送参数。
    ///
    /// `tmp_code` 是验证标记代码（风控页 tmp_token），
    /// `appkey`/`ts`/`sign` 是 APP 签名三件套。
    ///
    /// # Errors
    ///
    /// `tmp_code` 为空或签名不完整时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        tmp_code: impl Into<String>,
        appkey: impl Into<String>,
        ts: u64,
        sign: impl Into<String>,
    ) -> BpiResult<Self> {
        let tmp_code = tmp_code.into();
        if tmp_code.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "tmp_code",
                "value must not be empty",
            ));
        }
        let appkey = appkey.into();
        let sign = sign.into();
        if appkey.trim().is_empty() || sign.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "app_sign",
                "appkey and sign must not be empty",
            ));
        }

        Ok(Self {
            tmp_code,
            appkey,
            ts,
            sign,
            gee_challenge: None,
            gee_seccode: None,
            gee_validate: None,
            recaptcha_token: None,
        })
    }

    /// 回填人机验证结果（来自 [`LoginClient::pre_capture`]）。
    pub fn geetest(
        mut self,
        gee_challenge: impl Into<String>,
        gee_seccode: impl Into<String>,
        gee_validate: impl Into<String>,
        recaptcha_token: impl Into<String>,
    ) -> Self {
        self.gee_challenge = Some(gee_challenge.into());
        self.gee_seccode = Some(gee_seccode.into());
        self.gee_validate = Some(gee_validate.into());
        self.recaptcha_token = Some(recaptcha_token.into());
        self
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("disable_rcmd", "0".to_string()),
            ("sms_type", "loginTelCheck".to_string()),
            ("tmp_code", self.tmp_code.clone()),
        ];
        if let Some(value) = &self.gee_challenge {
            pairs.push(("gee_challenge", value.clone()));
        }
        if let Some(value) = &self.gee_seccode {
            pairs.push(("gee_seccode", value.clone()));
        }
        if let Some(value) = &self.gee_validate {
            pairs.push(("gee_validate", value.clone()));
        }
        if let Some(value) = &self.recaptcha_token {
            pairs.push(("recaptcha_token", value.clone()));
        }
        pairs.push(("appkey", self.appkey.clone()));
        pairs.push(("ts", self.ts.to_string()));
        pairs.push(("sign", self.sign.clone()));
        pairs
    }
}

/// 风控短信验证码校验的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeCenterSmsVerifyParams {
    code: String,
    tmp_code: String,
    request_id: String,
    source: String,
    captcha_key: String,
    appkey: String,
    ts: u64,
    sign: String,
}

impl SafeCenterSmsVerifyParams {
    /// 创建风控短信校验参数。
    ///
    /// `request_id` 与 `source` 从风控验证页 URL 解析；
    /// `captcha_key` 来自发送短信接口的响应。
    ///
    /// # Errors
    ///
    /// 任一必填字段为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        code: impl Into<String>,
        tmp_code: impl Into<String>,
        request_id: impl Into<String>,
        source: impl Into<String>,
        captcha_key: impl Into<String>,
        app_sign: crate::login::login_action::app_sms::AppSignParams,
    ) -> BpiResult<Self> {
        let params = Self {
            code: code.into(),
            tmp_code: tmp_code.into(),
            request_id: request_id.into(),
            source: source.into(),
            captcha_key: captcha_key.into(),
            appkey: app_sign.appkey,
            ts: app_sign.ts,
            sign: app_sign.sign,
        };

        for (field, value) in [
            ("code", &params.code),
            ("tmp_code", &params.tmp_code),
            ("request_id", &params.request_id),
            ("source", &params.source),
            ("captcha_key", &params.captcha_key),
        ] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }
        validate_app_sign(&params.appkey, params.ts, &params.sign)?;

        Ok(params)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("type", "loginTelCheck".to_string()),
            ("code", self.code.clone()),
            ("tmp_code", self.tmp_code.clone()),
            ("request_id", self.request_id.clone()),
            ("source", self.source.clone()),
            ("captcha_key", self.captcha_key.clone()),
            ("appkey", self.appkey.clone()),
            ("ts", self.ts.to_string()),
            ("sign", self.sign.clone()),
        ]
    }
}

/// TV 端扫码使用的 appkey 参数。
///
/// `appkey` 与 `sign` 由调用方按 APP 签名规则生成；
/// SDK 不内置 appkey/appsec 组合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginTvQrParams {
    appkey: String,
    ts: u64,
    sign: String,
}

impl LoginTvQrParams {
    /// 使用外部生成的 APP 签名创建参数。
    ///
    /// # Errors
    ///
    /// `appkey` 或 `sign` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(appkey: impl Into<String>, ts: u64, sign: impl Into<String>) -> BpiResult<Self> {
        let appkey = appkey.into();
        let sign = sign.into();
        if appkey.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "appkey",
                "appkey must not be empty",
            ));
        }
        if sign.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "sign",
                "sign must not be empty",
            ));
        }

        Ok(Self { appkey, ts, sign })
    }

    /// 申请二维码时的 query 参数（POST 参数置于 query string）。
    fn generate_query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("appkey", self.appkey.clone()),
            ("local_id", "0".to_string()),
            ("platform", "android".to_string()),
            ("mobi_app", "android_hd".to_string()),
            ("ts", self.ts.to_string()),
            ("sign", self.sign.clone()),
        ]
    }

    /// 轮询扫码状态时的 query 参数。
    fn poll_query_pairs(&self, auth_code: &str) -> Vec<(&'static str, String)> {
        vec![
            ("appkey", self.appkey.clone()),
            ("auth_code", auth_code.to_string()),
            ("local_id", "0".to_string()),
            ("platform", "android".to_string()),
            ("mobi_app", "android_hd".to_string()),
            ("ts", self.ts.to_string()),
            ("sign", self.sign.clone()),
        ]
    }
}

impl<'a> LoginClient<'a> {
    /// 申请 TV 端登录二维码。
    ///
    /// 返回的 `auth_code` 用于 [`Self::tv_qr_poll`] 轮询。
    pub async fn tv_qr_generate(&self, params: LoginTvQrParams) -> BpiResult<LoginTvQrCode> {
        self.client
            .post(TV_QR_AUTH_CODE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.generate_query_pairs())
            .send_bpi_payload("login.tv_qr_generate")
            .await
    }

    /// 轮询 TV 端扫码状态，成功后返回 `access_token` 等 APP 端凭据。
    pub async fn tv_qr_poll(
        &self,
        params: LoginTvQrParams,
        auth_code: &str,
    ) -> BpiResult<LoginTvQrPollData> {
        if auth_code.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "auth_code",
                "auth code must not be empty",
            ));
        }

        self.client
            .post(TV_QR_POLL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.poll_query_pairs(auth_code))
            .send_bpi_payload("login.tv_qr_poll")
            .await
    }

    /// 查询安全中心里的账号信息（用于风控验证）。
    pub async fn safe_center_info(&self) -> BpiResult<LoginSafeCenterInfo> {
        self.client
            .get(SAFE_CENTER_INFO_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.safe_center_info")
            .await
    }

    /// 查询当前账号的登录设备列表。
    pub async fn login_devices(&self) -> BpiResult<LoginDeviceList> {
        self.client
            .get(LOGIN_DEVICES_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.login_devices")
            .await
    }

    /// 获取风控验证需要的账号信息。
    ///
    /// `tmp_code` 是验证标记代码（风控验证页 URL 中的 tmp_token）。
    pub async fn safe_center_get_info(&self, tmp_code: &str) -> BpiResult<serde_json::Value> {
        if tmp_code.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "tmp_code",
                "value must not be empty",
            ));
        }

        self.client
            .get(SAFE_CENTER_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("tmp_code", tmp_code)])
            .send_bpi_payload("login.safe_center_get_info")
            .await
    }

    /// 申请人机验证，返回极验参数供风控短信发送回填。
    pub async fn pre_capture(&self) -> BpiResult<serde_json::Value> {
        self.client
            .post(PRE_CAPTURE_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.pre_capture")
            .await
    }

    /// 发送风控短信验证码。
    pub async fn safe_center_sms_code(
        &self,
        params: SafeCenterSmsCodeParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .post(SAFE_CENTER_SMS_SEND_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.safe_center_sms_code")
            .await
    }

    /// 提交风控短信验证码，成功后返回 OAuth 授权码。
    ///
    /// 授权码用于 [`crate::login::login_action::app_sms`] 的
    /// `oauth2_access_token` 换取 access_token。
    pub async fn safe_center_sms_verify(
        &self,
        params: SafeCenterSmsVerifyParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .post(SAFE_CENTER_SMS_VERIFY_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.safe_center_sms_verify")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tv_qr_params_reject_blank_appkey() {
        assert!(LoginTvQrParams::new("", 1, "sign").is_err());
        assert!(LoginTvQrParams::new("key", 1, " ").is_err());
    }

    #[test]
    fn tv_qr_params_serialize_documented_query() -> BpiResult<()> {
        let params = LoginTvQrParams::new("appkey", 1_700_000_000, "signature")?;

        assert_eq!(
            params.generate_query_pairs(),
            vec![
                ("appkey", "appkey".to_string()),
                ("local_id", "0".to_string()),
                ("platform", "android".to_string()),
                ("mobi_app", "android_hd".to_string()),
                ("ts", "1700000000".to_string()),
                ("sign", "signature".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn tv_qr_poll_query_carries_auth_code() -> BpiResult<()> {
        let params = LoginTvQrParams::new("appkey", 1, "sign")?;

        assert!(
            params
                .poll_query_pairs("code-123")
                .contains(&("auth_code", "code-123".to_string()))
        );
        Ok(())
    }

    #[test]
    fn tv_login_endpoints_match_documented_urls() {
        assert_eq!(
            TV_QR_AUTH_CODE_ENDPOINT,
            "https://passport.bilibili.com/x/passport-tv-login/qrcode/auth_code"
        );
        assert_eq!(
            TV_QR_POLL_ENDPOINT,
            "https://passport.bilibili.com/x/passport-tv-login/qrcode/poll"
        );
        assert_eq!(
            LOGIN_DEVICES_ENDPOINT,
            "https://passport.bilibili.com/x/safecenter/user_login_devices"
        );
    }
}
