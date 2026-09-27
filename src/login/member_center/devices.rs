//! TV 端扫码、安全中心与登录设备接口
//!
//! 参考 PiliPlus `Api.getTVCode` / `Api.qrcodePoll` / `Api.loginDevices` /
//! `Api.safeCenterGetInfo` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::login::LoginClient;
use crate::login::login_action::app_sms::{APP_STATISTICS, AppSignParams, validate_app_sign};
use crate::sign::app::AppSigner;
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

/// 登录设备列表查询参数。
///
/// 与 PiliPlus `LoginHttp.loginDevices` 一致：`local_id` 与 `buvid` 取同一个
/// 游客 buvid，使用 android_hd 公共参数与 HD 版 `statistics`；`csrf` 与
/// `access_key` 均参与签名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginDevicesParams {
    buvid: String,
    csrf: String,
    access_key: String,
    app_sign: AppSignParams,
}

impl LoginDevicesParams {
    /// 创建登录设备列表查询参数。
    ///
    /// `buvid` 为游客标识（与 PiliPlus `LoginUtils.buvid` 一致）。
    ///
    /// # Errors
    ///
    /// `buvid`、`csrf` 或 `access_key` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        buvid: impl Into<String>,
        csrf: impl Into<String>,
        access_key: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let buvid = buvid.into();
        let csrf = csrf.into();
        let access_key = access_key.into();

        for (field, value) in [
            ("buvid", &buvid),
            ("csrf", &csrf),
            ("access_key", &access_key),
        ] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }

        Ok(Self {
            buvid,
            csrf,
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
            .query_pairs()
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
        buvid: impl Into<String>,
        csrf: impl Into<String>,
        access_key: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            buvid,
            csrf,
            access_key,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("local_id", self.buvid.clone()),
            ("buvid", self.buvid.clone()),
            ("device_name", "android".to_string()),
            ("device_platform", "android".to_string()),
            ("csrf", self.csrf.clone()),
            ("mobi_app", "android_hd".to_string()),
            ("platform", "android".to_string()),
            ("access_key", self.access_key.clone()),
            ("statistics", APP_STATISTICS.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ]
    }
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

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::geetest`]）不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .form_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.appkey = signer.appkey().to_string();
        self.ts = ts;
        self.sign = sign;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需回填极验人机验证结果，请在调用本方法之前使用 [`Self::geetest`]，
    /// 使验证参数参与签名。
    pub fn new_signed(tmp_code: impl Into<String>, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(tmp_code, signer.appkey(), ts, "0")?;
        params.sign_with(signer, ts)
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
        self.appkey = signer.appkey().to_string();
        self.ts = ts;
        self.sign = sign;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    pub fn new_signed(
        code: impl Into<String>,
        tmp_code: impl Into<String>,
        request_id: impl Into<String>,
        source: impl Into<String>,
        captcha_key: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            code,
            tmp_code,
            request_id,
            source,
            captcha_key,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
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

    /// 使用 [`AppSigner`] 生成申请二维码时的签名参数。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后按申请二维码参数集重新签名。
    pub fn new_signed(signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let params = Self::new(signer.appkey(), ts, "0")?;
        let base = params
            .generate_query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        Ok(Self {
            appkey: signer.appkey().to_string(),
            ts,
            sign,
        })
    }

    /// 使用 [`AppSigner`] 重新生成轮询扫码状态时的签名参数。
    ///
    /// `auth_code` 参与签名，因此轮询前必须用本方法基于最新参数集重新签名；
    /// 每次轮询建议传入新的时间戳 [`AppSigner::now`]。
    ///
    /// # Errors
    ///
    /// `auth_code` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn signed_for_poll(
        mut self,
        auth_code: &str,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        if auth_code.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "auth_code",
                "auth code must not be empty",
            ));
        }
        let base = self
            .poll_query_pairs(auth_code)
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.appkey = signer.appkey().to_string();
        self.ts = ts;
        self.sign = sign;
        Ok(self)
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
    pub async fn login_devices(&self, params: LoginDevicesParams) -> BpiResult<LoginDeviceList> {
        self.client
            .get(LOGIN_DEVICES_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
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

    #[test]
    fn tv_qr_new_signed_covers_generate_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LoginTvQrParams::new_signed(&signer, ts)?;
        let expected = signer.sign_at(
            params
                .generate_query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.appkey, signer.appkey());
        assert_eq!(params.ts, ts);
        assert_eq!(params.sign, expected);
        Ok(())
    }

    #[test]
    fn tv_qr_signed_for_poll_covers_auth_code_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params =
            LoginTvQrParams::new_signed(&signer, ts)?.signed_for_poll("code-123", &signer, ts)?;
        let expected = signer.sign_at(
            params
                .poll_query_pairs("code-123")
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.appkey, signer.appkey());
        assert_eq!(params.ts, ts);
        assert_eq!(params.sign, expected);
        Ok(())
    }

    #[test]
    fn safe_center_sms_code_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = SafeCenterSmsCodeParams::new_signed("tmp-code", &signer, ts)?;
        let expected = signer.sign_at(
            params
                .form_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.appkey, signer.appkey());
        assert_eq!(params.ts, ts);
        assert_eq!(params.sign, expected);
        Ok(())
    }

    #[test]
    fn safe_center_sms_verify_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = SafeCenterSmsVerifyParams::new_signed(
            "123456",
            "tmp-code",
            "request-id",
            "source",
            "captcha_key",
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

        assert_eq!(params.appkey, signer.appkey());
        assert_eq!(params.ts, ts);
        assert_eq!(params.sign, expected);
        Ok(())
    }

    #[test]
    fn login_devices_params_include_hd_app_defaults() -> BpiResult<()> {
        let params = LoginDevicesParams::new(
            "buvid",
            "csrf",
            "access-key",
            AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")?,
        )?;
        let pairs = params.query_pairs();

        assert!(pairs.contains(&("local_id", "buvid".to_string())));
        assert!(pairs.contains(&("buvid", "buvid".to_string())));
        assert!(pairs.contains(&("mobi_app", "android_hd".to_string())));
        assert!(pairs.contains(&("device_name", "android".to_string())));
        assert!(pairs.contains(&("statistics", APP_STATISTICS.to_string())));
        assert!(pairs.contains(&("access_key", "access-key".to_string())));
        Ok(())
    }

    #[test]
    fn login_devices_params_reject_blank_buvid() -> BpiResult<()> {
        assert!(
            LoginDevicesParams::new(
                " ",
                "csrf",
                "access-key",
                AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")?,
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn login_devices_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LoginDevicesParams::new_signed("buvid", "csrf", "access-key", &signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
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
