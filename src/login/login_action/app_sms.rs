//! APP 端短信登录与 access_token 刷新接口
//!
//! 参考 PiliPlus `LoginHttp.sendSmsCode` / `loginBySms` / `oauth2AccessToken`
//! 的实际调用参数。APP 端接口使用 APP 签名：`appkey`、`ts`、`sign`
//! 由调用方按 APP 签名规则生成并随表单一起提交，SDK 不内置 appsec。

use serde::{Deserialize, Serialize};

use crate::login::LoginClient;
use crate::sign::app::AppSigner;
use crate::{BilibiliRequest, BpiError, BpiResult};

const APP_SMS_SEND_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-login/sms/send";
const APP_SMS_LOGIN_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-login/login/sms";
const OAUTH2_ACCESS_TOKEN_ENDPOINT: &str =
    "https://passport.bilibili.com/x/passport-login/oauth2/access_token";
const OAUTH2_LOGIN_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-login/oauth2/login";

/// APP 端固定统计串（`Constants.statistics`）。
pub const APP_STATISTICS: &str = r#"{"appId":5,"platform":3,"version":"2.0.1","abtest":""}"#;

/// 生成短信登录的 `login_session_id`：`md5(buvid + 毫秒时间戳)`。
pub fn login_session_id(buvid: &str, millis: u64) -> String {
    let digest = md5::compute(format!("{buvid}{millis}"));
    format!("{digest:x}")
}

/// 验证必填的 APP 签名三件套。
pub(crate) fn validate_app_sign(appkey: &str, ts: u64, sign: &str) -> BpiResult<()> {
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
    if ts == 0 {
        return Err(BpiError::invalid_parameter("ts", "ts must not be zero"));
    }
    Ok(())
}

/// APP 签名三件套。
///
/// `appkey` 与 `sign` 由调用方按 APP 签名规则生成，
/// `ts` 必须与参与签名的秒级时间戳一致；SDK 不内置 appsec。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSignParams {
    /// APP 签名 appkey。
    pub appkey: String,
    /// 参与签名的秒级时间戳。
    pub ts: u64,
    /// APP 签名值。
    pub sign: String,
}

impl AppSignParams {
    /// 使用外部生成的 APP 签名创建参数。
    ///
    /// # Errors
    ///
    /// `appkey` 或 `sign` 为空、`ts` 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(appkey: impl Into<String>, ts: u64, sign: impl Into<String>) -> BpiResult<Self> {
        let params = Self {
            appkey: appkey.into(),
            ts,
            sign: sign.into(),
        };
        validate_app_sign(&params.appkey, params.ts, &params.sign)?;
        Ok(params)
    }

    /// 使用给定 appkey 与 ts 创建占位签名，供参数 builder 组装后
    /// 调用 [`sign_with`](Self::sign_with) 自动签名使用。
    ///
    /// `sign` 以 `"0"` 占位以满足各参数构造的必填校验，真正的签名由
    /// [`sign_with`](Self::sign_with) 基于完整参数集计算后替换。
    pub fn placeholder(appkey: impl Into<String>, ts: u64) -> Self {
        Self {
            appkey: appkey.into(),
            ts,
            sign: "0".to_string(),
        }
    }

    /// 使用 [`AppSigner`] 与给定参数集自动生成签名三件套。
    ///
    /// `ts` 取当前时间戳；需要固定时间戳时使用 [`Self::generate_at`]。
    ///
    /// # Errors
    ///
    /// 参数集为空或签名器校验失败时返回 [`BpiError`]。
    pub fn generate<I, K, V>(signer: &AppSigner, params: I) -> BpiResult<Self>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        Self::generate_at(signer, params, AppSigner::now())
    }

    /// 使用 [`AppSigner`] 与给定参数集在指定时间戳下自动生成签名三件套。
    ///
    /// # Errors
    ///
    /// 参数集为空或签名器校验失败时返回 [`BpiError`]。
    pub fn generate_at<I, K, V>(signer: &AppSigner, params: I, ts: u64) -> BpiResult<Self>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let sign = signer.sign_at(params, ts)?;
        Self::new(signer.appkey(), ts, sign)
    }
}

/// 极验人机验证结果，APP 短信发送时可选回填。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppGeetestResult {
    /// 极验 challenge。
    pub challenge: Option<String>,
    /// 极验 seccode。
    pub seccode: Option<String>,
    /// 极验 validate。
    pub validate: Option<String>,
    /// 人机验证 token。
    pub recaptcha_token: Option<String>,
}

/// `/x/passport-login/sms/send`（APP 端）的参数。
///
/// `login_session_id` 使用 [`login_session_id`] 生成，参与签名，
/// 因此由调用方生成后传入。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginAppSmsCodeParams {
    tel: String,
    cid: String,
    buvid: String,
    login_session_id: String,
    appkey: String,
    ts: u64,
    sign: String,
    geetest: AppGeetestResult,
}

impl LoginAppSmsCodeParams {
    /// 创建 APP 端短信验证码发送参数。
    ///
    /// `cid` 是国际电话区号 ID，`buvid` 是设备标识，
    /// `login_session_id` 是 [`login_session_id`] 生成的值，
    /// `appkey`/`ts`/`sign` 是 APP 签名三件套（`ts` 必须与参与签名的值一致）。
    ///
    /// # Errors
    ///
    /// 手机号、区号或 buvid 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        tel: impl Into<String>,
        cid: impl Into<String>,
        buvid: impl Into<String>,
        login_session_id: impl Into<String>,
        appkey: impl Into<String>,
        ts: u64,
        sign: impl Into<String>,
    ) -> BpiResult<Self> {
        let tel = tel.into();
        let cid = cid.into();
        let buvid = buvid.into();
        let login_session_id = login_session_id.into();

        for (field, value) in [
            ("tel", &tel),
            ("cid", &cid),
            ("buvid", &buvid),
            ("login_session_id", &login_session_id),
        ] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }
        let (appkey, sign) = (appkey.into(), sign.into());
        validate_app_sign(&appkey, ts, &sign)?;

        Ok(Self {
            tel,
            cid,
            buvid,
            login_session_id,
            appkey,
            ts,
            sign,
            geetest: AppGeetestResult::default(),
        })
    }

    /// 回填极验人机验证结果（触发人机验证后）。
    pub fn geetest(mut self, geetest: AppGeetestResult) -> Self {
        self.geetest = geetest;
        self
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
        tel: impl Into<String>,
        cid: impl Into<String>,
        buvid: impl Into<String>,
        login_session_id: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            tel,
            cid,
            buvid,
            login_session_id,
            signer.appkey(),
            ts,
            "0",
        )?;
        params.sign_with(signer, ts)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("build", "2001100".to_string()),
            ("buvid", self.buvid.clone()),
            ("c_locale", "zh_CN".to_string()),
            ("channel", "master".to_string()),
            ("cid", self.cid.clone()),
            ("disable_rcmd", "0".to_string()),
            ("local_id", self.buvid.clone()),
            ("login_session_id", self.login_session_id.clone()),
            ("mobi_app", "android_hd".to_string()),
            ("platform", "android".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("tel", self.tel.clone()),
            ("ts", self.ts.to_string()),
        ];

        if let Some(challenge) = &self.geetest.challenge {
            pairs.push(("gee_challenge", challenge.clone()));
        }
        if let Some(seccode) = &self.geetest.seccode {
            pairs.push(("gee_seccode", seccode.clone()));
        }
        if let Some(validate) = &self.geetest.validate {
            pairs.push(("gee_validate", validate.clone()));
        }
        if let Some(recaptcha_token) = &self.geetest.recaptcha_token {
            pairs.push(("recaptcha_token", recaptcha_token.clone()));
        }

        pairs.push(("appkey", self.appkey.clone()));
        pairs.push(("sign", self.sign.clone()));
        pairs
    }
}

/// `/x/passport-login/login/sms`（APP 端）的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginAppSmsLoginParams {
    tel: String,
    cid: String,
    code: String,
    captcha_key: String,
    buvid: String,
    dt: String,
    appkey: String,
    ts: u64,
    sign: String,
}

impl LoginAppSmsLoginParams {
    /// 创建 APP 端短信验证码登录参数。
    ///
    /// `captcha_key` 来自发送验证码接口的响应，
    /// `dt` 是 RSA 加密的 16 位随机串（公钥来自 `web_key`）。
    ///
    /// # Errors
    ///
    /// 任一必填字段为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        tel: impl Into<String>,
        cid: impl Into<String>,
        code: impl Into<String>,
        captcha_key: impl Into<String>,
        buvid: impl Into<String>,
        dt: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let params = Self {
            tel: tel.into(),
            cid: cid.into(),
            code: code.into(),
            captcha_key: captcha_key.into(),
            buvid: buvid.into(),
            dt: dt.into(),
            appkey: app_sign.appkey,
            ts: app_sign.ts,
            sign: app_sign.sign,
        };

        for (field, value) in [
            ("tel", &params.tel),
            ("cid", &params.cid),
            ("code", &params.code),
            ("captcha_key", &params.captcha_key),
            ("buvid", &params.buvid),
            ("dt", &params.dt),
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
    ///
    /// 参数对应登录必填字段，数量固定，故允许过多参数警告。
    #[allow(clippy::too_many_arguments)]
    pub fn new_signed(
        tel: impl Into<String>,
        cid: impl Into<String>,
        code: impl Into<String>,
        captcha_key: impl Into<String>,
        buvid: impl Into<String>,
        dt: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            tel,
            cid,
            code,
            captcha_key,
            buvid,
            dt,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("bili_local_id", self.buvid.clone()),
            ("build", "2001100".to_string()),
            ("buvid", self.buvid.clone()),
            ("c_locale", "zh_CN".to_string()),
            ("captcha_key", self.captcha_key.clone()),
            ("channel", "master".to_string()),
            ("cid", self.cid.clone()),
            ("code", self.code.clone()),
            ("device", "phone".to_string()),
            ("device_id", self.buvid.clone()),
            ("device_name", "vivo".to_string()),
            ("device_platform", "Android14vivo".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("dt", self.dt.clone()),
            (
                "from_pv",
                "main.my-information.my-login.0.click".to_string(),
            ),
            (
                "from_url",
                "bilibili%3A%2F%2Fuser_center%2Fmine".to_string(),
            ),
            ("local_id", self.buvid.clone()),
            ("mobi_app", "android_hd".to_string()),
            ("platform", "android".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("tel", self.tel.clone()),
            ("ts", self.ts.to_string()),
            ("appkey", self.appkey.clone()),
            ("sign", self.sign.clone()),
        ]
    }
}

/// APP 端密码登录参数。
///
/// `encrypted_password` 是 `RSA(hash + 明文密码)` 的 base64；
/// `dt` 是 RSA 加密的 16 位随机串的 base64。两者都由调用方
/// 使用 `web_key` 返回的 salt 与公钥生成。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginAppPasswordParams {
    username: String,
    encrypted_password: String,
    dt: String,
    buvid: String,
    app_sign: AppSignParams,
    geetest: AppGeetestResult,
}

impl LoginAppPasswordParams {
    /// 创建 APP 密码登录参数。
    ///
    /// # Errors
    ///
    /// 任一必填字段为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        username: impl Into<String>,
        encrypted_password: impl Into<String>,
        dt: impl Into<String>,
        buvid: impl Into<String>,
        app_sign: AppSignParams,
    ) -> BpiResult<Self> {
        let params = Self {
            username: username.into(),
            encrypted_password: encrypted_password.into(),
            dt: dt.into(),
            buvid: buvid.into(),
            app_sign,
            geetest: AppGeetestResult::default(),
        };

        for (field, value) in [
            ("username", &params.username),
            ("password", &params.encrypted_password),
            ("dt", &params.dt),
            ("buvid", &params.buvid),
        ] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }

        Ok(params)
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
        self.app_sign = AppSignParams::new(signer.appkey(), ts, &sign)?;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需回填极验人机验证结果，请在调用本方法之前使用 [`Self::geetest`]，
    /// 使验证参数参与签名。
    pub fn new_signed(
        username: impl Into<String>,
        encrypted_password: impl Into<String>,
        dt: impl Into<String>,
        buvid: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            username,
            encrypted_password,
            dt,
            buvid,
            AppSignParams::placeholder(signer.appkey(), ts),
        )?;
        params.sign_with(signer, ts)
    }

    /// 回填极验人机验证结果（触发人机验证后）。
    pub fn geetest(mut self, geetest: AppGeetestResult) -> Self {
        self.geetest = geetest;
        self
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("bili_local_id", self.buvid.clone()),
            ("build", "2001100".to_string()),
            ("buvid", self.buvid.clone()),
            ("c_locale", "zh_CN".to_string()),
            ("channel", "master".to_string()),
            ("device", "phone".to_string()),
            ("device_id", self.buvid.clone()),
            ("device_name", "vivo".to_string()),
            ("device_platform", "Android14vivo".to_string()),
            ("disable_rcmd", "0".to_string()),
            ("dt", self.dt.clone()),
            (
                "from_pv",
                "main.homepage.avatar-nologin.all.click".to_string(),
            ),
            ("from_url", "bilibili%3A%2F%2Fpegasus%2Fpromo".to_string()),
            ("local_id", self.buvid.clone()),
            ("mobi_app", "android_hd".to_string()),
            ("password", self.encrypted_password.clone()),
            ("permission", "ALL".to_string()),
            ("platform", "android".to_string()),
            ("s_locale", "zh_CN".to_string()),
            ("statistics", APP_STATISTICS.to_string()),
            ("username", self.username.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("sign", self.app_sign.sign.clone()),
        ];

        if let Some(challenge) = &self.geetest.challenge {
            pairs.push(("gee_challenge", challenge.clone()));
        }
        if let Some(seccode) = &self.geetest.seccode {
            pairs.push(("gee_seccode", seccode.clone()));
        }
        if let Some(validate) = &self.geetest.validate {
            pairs.push(("gee_validate", validate.clone()));
        }
        if let Some(recaptcha_token) = &self.geetest.recaptcha_token {
            pairs.push(("recaptcha_token", recaptcha_token.clone()));
        }

        pairs
    }
}

/// `/x/passport-login/oauth2/access_token` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginOauth2AccessTokenParams {
    code: String,
    buvid: String,
    appkey: String,
    ts: u64,
    sign: String,
}

impl LoginOauth2AccessTokenParams {
    /// 创建授权码换取 access_token 的参数。
    ///
    /// `code` 是风控短信验证通过后返回的授权码。
    ///
    /// # Errors
    ///
    /// 授权码或 buvid 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        code: impl Into<String>,
        buvid: impl Into<String>,
        appkey: impl Into<String>,
        ts: u64,
        sign: impl Into<String>,
    ) -> BpiResult<Self> {
        let code = code.into();
        let buvid = buvid.into();
        for (field, value) in [("code", &code), ("buvid", &buvid)] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }
        let (appkey, sign) = (appkey.into(), sign.into());
        validate_app_sign(&appkey, ts, &sign)?;

        Ok(Self {
            code,
            buvid,
            appkey,
            ts,
            sign,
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
        buvid: impl Into<String>,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(
            code,
            buvid,
            signer.appkey(),
            ts,
            AppSignParams::placeholder(signer.appkey(), ts).sign,
        )?;
        params.sign_with(signer, ts)
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("build", "2001100".to_string()),
            ("buvid", self.buvid.clone()),
            ("code", self.code.clone()),
            ("disable_rcmd", "0".to_string()),
            ("grant_type", "authorization_code".to_string()),
            ("local_id", self.buvid.clone()),
            ("mobi_app", "android_hd".to_string()),
            ("platform", "android".to_string()),
            ("ts", self.ts.to_string()),
            ("appkey", self.appkey.clone()),
            ("sign", self.sign.clone()),
        ]
    }
}

/// APP 端短信发送的响应载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSmsSendData {
    /// 短信登录 token，供登录接口使用。
    #[serde(default)]
    pub captcha_key: String,
    /// 人机验证页面地址，非空表示需要先完成人机验证。
    #[serde(default)]
    pub recaptcha_url: String,
}

/// APP 端短信登录的响应载荷。
///
/// 成功时含 `token_info` 与 `cookie_info.cookies`，结构随版本变化，
/// 保留原始 JSON 由调用方解析。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppSmsLoginData {
    #[serde(flatten)]
    pub raw: serde_json::Map<String, serde_json::Value>,
}

impl<'a> LoginClient<'a> {
    /// 发送 APP 端短信验证码。
    ///
    /// 仅当 `code == 0` 且 `data.recaptcha_url` 为空时视为发送成功。
    pub async fn app_sms_code(&self, params: LoginAppSmsCodeParams) -> BpiResult<AppSmsSendData> {
        self.client
            .post(APP_SMS_SEND_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.app_sms_code")
            .await
    }

    /// 使用短信验证码登录（APP 端）。
    ///
    /// 成功后 Cookie 与 access_token 信息在返回的 `data` 中，
    /// 由调用方保存并调用 [`BpiClient::set_account_from_cookie_str`] 之类的
    /// 接口应用登录态。
    pub async fn login_with_app_sms(
        &self,
        params: LoginAppSmsLoginParams,
    ) -> BpiResult<AppSmsLoginData> {
        self.client
            .post(APP_SMS_LOGIN_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.login_with_app_sms")
            .await
    }

    /// 用授权码换取 access_token 完成风控登录。
    pub async fn oauth2_access_token(
        &self,
        params: LoginOauth2AccessTokenParams,
    ) -> BpiResult<AppSmsLoginData> {
        self.client
            .post(OAUTH2_ACCESS_TOKEN_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.oauth2_access_token")
            .await
    }

    /// 使用密码登录（APP 端）。
    ///
    /// 风控时返回的 `data.url` 为验证页地址，需进入风控验证流程。
    pub async fn login_with_app_password(
        &self,
        params: LoginAppPasswordParams,
    ) -> BpiResult<AppSmsLoginData> {
        self.client
            .post(OAUTH2_LOGIN_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("login.login_with_app_password")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const TEST_BUVID: &str = "1234567890abcdef";

    fn app_key() -> &'static str {
        "dfca71928277209b"
    }

    #[test]
    fn login_session_id_matches_md5_of_buvid_and_millis() {
        assert_eq!(
            login_session_id("buvid", 1_700_000_000_123),
            "ad6a7c9542601ffad7bee54a4472d01d"
        );
    }

    #[test]
    fn app_sms_code_params_fill_fixed_fields() -> BpiResult<()> {
        let params = LoginAppSmsCodeParams::new(
            "13800000000",
            "86",
            TEST_BUVID,
            login_session_id(TEST_BUVID, 1_700_000_000_123),
            app_key(),
            1_700_000_000,
            "signature",
        )?;
        let form = params.form_pairs();

        assert!(form.contains(&("mobi_app", "android_hd".to_string())));
        assert!(form.contains(&("statistics", APP_STATISTICS.to_string())));
        assert!(form.contains(&("appkey", app_key().to_string())));
        assert!(form.contains(&("sign", "signature".to_string())));
        assert!(form.contains(&("local_id", TEST_BUVID.to_string())));
        Ok(())
    }

    #[test]
    fn app_sms_code_params_reject_blank_tel() {
        assert!(
            LoginAppSmsCodeParams::new("", "86", TEST_BUVID, "sid", app_key(), 1, "s").is_err()
        );
    }

    #[test]
    fn app_sms_login_params_include_device_fingerprints() -> BpiResult<()> {
        let params = LoginAppSmsLoginParams::new(
            "13800000000",
            "86",
            "123456",
            "captcha-key",
            TEST_BUVID,
            "encrypted-dt",
            AppSignParams::new(app_key(), 1_700_000_000, "signature")?,
        )?;
        let form = params.form_pairs();

        assert!(form.contains(&("device", "phone".to_string())));
        assert!(form.contains(&("device_name", "vivo".to_string())));
        assert!(form.contains(&("device_platform", "Android14vivo".to_string())));
        assert!(form.contains(&("bili_local_id", TEST_BUVID.to_string())));
        Ok(())
    }

    #[test]
    fn oauth2_params_use_authorization_code_grant() -> BpiResult<()> {
        let params = LoginOauth2AccessTokenParams::new("code", TEST_BUVID, app_key(), 1, "s")?;

        assert!(
            params
                .form_pairs()
                .contains(&("grant_type", "authorization_code".to_string()))
        );
        Ok(())
    }

    #[test]
    fn app_sms_send_envelope_decodes_captcha_key() -> BpiResult<()> {
        let payload = ApiEnvelope::<AppSmsSendData>::from_slice(
            br#"{"code":0,"message":"0","data":{"captcha_key":"key","recaptcha_url":""}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.captcha_key, "key");
        assert!(payload.recaptcha_url.is_empty());
        Ok(())
    }

    #[test]
    fn app_sms_endpoints_match_documented_urls() {
        assert_eq!(
            APP_SMS_SEND_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/sms/send"
        );
        assert_eq!(
            APP_SMS_LOGIN_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/login/sms"
        );
        assert_eq!(
            OAUTH2_ACCESS_TOKEN_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/oauth2/access_token"
        );
    }

    #[test]
    fn sms_code_params_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LoginAppSmsCodeParams::new_signed(
            "13800000000",
            "86",
            TEST_BUVID,
            login_session_id(TEST_BUVID, 1_700_000_000_123),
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
    fn sms_login_params_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LoginAppSmsLoginParams::new_signed(
            "13800000000",
            "86",
            "123456",
            "captcha_key",
            TEST_BUVID,
            "dt",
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
    fn password_params_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LoginAppPasswordParams::new_signed(
            "user",
            "encrypted",
            "dt",
            TEST_BUVID,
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

    #[test]
    fn oauth2_access_token_params_new_signed_covers_sent_form() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = LoginOauth2AccessTokenParams::new_signed("code", TEST_BUVID, &signer, ts)?;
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
}
