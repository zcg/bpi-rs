//! Cookie 刷新保活接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/login/cookie_refresh.md)
//!
//! 完整刷新流程：
//!
//! 1. [`LoginClient::cookie_info`] 检查是否需要刷新，取得服务器时间戳。
//! 2. 使用该时间戳在外部生成 `correspondPath`（RSA-OAEP 加密 `refresh_{timestamp}`
//!    后十六进制编码；公钥见 bilibili-API-collect `cookie_refresh.md`）。
//! 3. [`LoginClient::refresh_csrf`] 用 `correspondPath` 取得实时刷新口令。
//! 4. [`LoginClient::cookie_refresh`] 用 `refresh_csrf` 与持久化 `refresh_token`
//!    换取新 Cookie 与新 `refresh_token`。
//! 5. 用新 Cookie 调用 [`LoginClient::confirm_refresh`] 让旧 `refresh_token` 失效。
//!
//! 本 crate 不生成 `correspondPath`，也不持久化 `refresh_token`；
//! 两者都由调用方掌握，与二维码登录的职责划分一致。

use serde::{Deserialize, Serialize};

use crate::login::client::LoginClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const COOKIE_INFO_ENDPOINT: &str = "https://passport.bilibili.com/x/passport-login/web/cookie/info";
const CORRESPOND_ENDPOINT_PREFIX: &str = "https://www.bilibili.com/correspond/1/";
const COOKIE_REFRESH_ENDPOINT: &str =
    "https://passport.bilibili.com/x/passport-login/web/cookie/refresh";
const CONFIRM_REFRESH_ENDPOINT: &str =
    "https://passport.bilibili.com/x/passport-login/web/confirm/refresh";

/// `/x/passport-login/web/cookie/info` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoginCookieInfo {
    /// 是否应该刷新 Cookie。
    pub refresh: bool,
    /// 服务器当前毫秒时间戳，用于生成 `correspondPath`。
    #[serde(default)]
    pub timestamp: i64,
}

/// `/x/passport-login/web/cookie/refresh` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginCookieRefreshData {
    /// 刷新状态，`0` 表示成功。
    #[serde(default)]
    pub status: i32,
    /// 附加消息。
    #[serde(default)]
    pub message: String,
    /// 新的持久化刷新口令，需要调用方保存并在确认后替换旧值。
    pub refresh_token: String,
}

/// `/correspond/1/{correspondPath}` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginCorrespondParams {
    correspond_path: String,
}

impl LoginCorrespondParams {
    /// 使用外部生成的 `correspondPath` 创建参数。
    ///
    /// `correspondPath` 是 RSA-OAEP 加密 `refresh_{timestamp}` 后的十六进制串。
    ///
    /// # Errors
    ///
    /// 传入值为空或包含非十六进制字符时返回 [`BpiError::InvalidParameter`]。
    pub fn new(correspond_path: impl Into<String>) -> BpiResult<Self> {
        let correspond_path = correspond_path.into();
        let trimmed = correspond_path.trim();

        if trimmed.is_empty() {
            return Err(BpiError::invalid_parameter(
                "correspondPath",
                "correspond path must not be empty",
            ));
        }
        if !trimmed.chars().all(|ch| ch.is_ascii_hexdigit()) {
            return Err(BpiError::invalid_parameter(
                "correspondPath",
                "correspond path must be a hex string",
            ));
        }

        Ok(Self {
            correspond_path: trimmed.to_string(),
        })
    }

    pub(crate) fn url(&self) -> String {
        format!("{CORRESPOND_ENDPOINT_PREFIX}{}", self.correspond_path)
    }
}

/// `/x/passport-login/web/cookie/refresh` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginCookieRefreshParams {
    refresh_csrf: String,
    refresh_token: String,
}

impl LoginCookieRefreshParams {
    /// 使用实时刷新口令与持久化刷新口令创建参数。
    ///
    /// # Errors
    ///
    /// 任一口令为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        refresh_csrf: impl Into<String>,
        refresh_token: impl Into<String>,
    ) -> BpiResult<Self> {
        let refresh_csrf = refresh_csrf.into();
        let refresh_token = refresh_token.into();

        if refresh_csrf.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "refresh_csrf",
                "refresh csrf must not be empty",
            ));
        }
        if refresh_token.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "refresh_token",
                "refresh token must not be empty",
            ));
        }

        Ok(Self {
            refresh_csrf,
            refresh_token,
        })
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("csrf", csrf.to_string()),
            ("refresh_csrf", self.refresh_csrf.clone()),
            ("source", "main_web".to_string()),
            ("refresh_token", self.refresh_token.clone()),
        ]
    }
}

/// `/x/passport-login/web/confirm/refresh` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginConfirmRefreshParams {
    refresh_token: String,
}

impl LoginConfirmRefreshParams {
    /// 使用旧的持久化刷新口令创建参数。
    ///
    /// # Errors
    ///
    /// 口令为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(refresh_token: impl Into<String>) -> BpiResult<Self> {
        let refresh_token = refresh_token.into();
        if refresh_token.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "refresh_token",
                "refresh token must not be empty",
            ));
        }

        Ok(Self { refresh_token })
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("csrf", csrf.to_string()),
            ("refresh_token", self.refresh_token.clone()),
        ]
    }
}

/// 从 correspond 页面 HTML 中提取 `refresh_csrf`。
///
/// 页面中的口令位于 `<div id="1-name">...</div>` 元素内。
pub(crate) fn extract_refresh_csrf(html: &str) -> BpiResult<String> {
    let marker = r#"id="1-name""#;
    let start = html
        .find(marker)
        .ok_or_else(|| BpiError::parse("correspond 页面中缺少 refresh_csrf 元素"))?;
    let rest = &html[start + marker.len()..];
    let content_start = rest
        .find('>')
        .ok_or_else(|| BpiError::parse("correspond 页面 refresh_csrf 元素格式异常"))?
        + 1;
    let content_end = rest[content_start..]
        .find('<')
        .ok_or_else(|| BpiError::parse("correspond 页面 refresh_csrf 元素格式异常"))?
        + content_start;

    let token = rest[content_start..content_end].trim();
    if token.is_empty() {
        return Err(BpiError::parse("correspond 页面 refresh_csrf 为空"));
    }

    Ok(token.to_string())
}

impl<'a> LoginClient<'a> {
    /// 检查当前 Cookie 是否需要刷新。
    pub async fn cookie_info(&self) -> BpiResult<LoginCookieInfo> {
        let csrf = self.client.csrf()?;

        self.client
            .get(COOKIE_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .send_bpi_payload("login.cookie_info")
            .await
    }

    /// 访问 correspond 页面并提取实时刷新口令 `refresh_csrf`。
    pub async fn refresh_csrf(&self, params: LoginCorrespondParams) -> BpiResult<String> {
        let bytes = self
            .client
            .get(&params.url())
            .with_bilibili_headers()
            .send_request("login.refresh_csrf")
            .await?;
        let html = String::from_utf8_lossy(&bytes);

        extract_refresh_csrf(&html)
    }

    /// 刷新 Cookie 并返回新的持久化刷新口令。
    ///
    /// 成功后新 Cookie 已写入客户端的 cookie jar；
    /// 调用方应保存返回的 `refresh_token`，再执行 [`Self::confirm_refresh`]。
    pub async fn cookie_refresh(
        &self,
        params: LoginCookieRefreshParams,
    ) -> BpiResult<LoginCookieRefreshData> {
        let csrf = self.client.csrf()?;

        self.client
            .post(COOKIE_REFRESH_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("login.cookie_refresh")
            .await
    }

    /// 确认刷新，使旧的持久化刷新口令失效。
    ///
    /// 必须在 [`Self::cookie_refresh`] 成功、客户端已持有新 Cookie 后调用，
    /// 传入的是旧的 `refresh_token`。
    pub async fn confirm_refresh(&self, params: LoginConfirmRefreshParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(CONFIRM_REFRESH_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("login.confirm_refresh")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn correspond_params_accept_hex_path() -> BpiResult<()> {
        let params = LoginCorrespondParams::new("0a1B2c3D")?;

        assert_eq!(
            params.url(),
            "https://www.bilibili.com/correspond/1/0a1B2c3D"
        );
        Ok(())
    }

    #[test]
    fn correspond_params_reject_non_hex_path() {
        let err = LoginCorrespondParams::new("not-hex!").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "correspondPath",
                ..
            }
        ));
    }

    #[test]
    fn correspond_params_reject_empty_path() {
        let err = LoginCorrespondParams::new("  ").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "correspondPath",
                ..
            }
        ));
    }

    #[test]
    fn cookie_refresh_params_order_matches_documented_form() -> BpiResult<()> {
        let params = LoginCookieRefreshParams::new("realtime-token", "persistent-token")?;

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("csrf", "csrf-token".to_string()),
                ("refresh_csrf", "realtime-token".to_string()),
                ("source", "main_web".to_string()),
                ("refresh_token", "persistent-token".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn cookie_refresh_params_reject_empty_tokens() {
        assert!(LoginCookieRefreshParams::new("", "token").is_err());
        assert!(LoginCookieRefreshParams::new("token", "").is_err());
    }

    #[test]
    fn confirm_refresh_params_reject_empty_token() {
        let err = LoginConfirmRefreshParams::new(" ").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "refresh_token",
                ..
            }
        ));
    }

    #[test]
    fn extract_refresh_csrf_reads_correspond_div() -> BpiResult<()> {
        let html = r#"<html><body><div id="1-name">abcdef0123456789</div></body></html>"#;

        assert_eq!(extract_refresh_csrf(html)?, "abcdef0123456789");
        Ok(())
    }

    #[test]
    fn extract_refresh_csrf_fails_without_marker() {
        assert!(extract_refresh_csrf("<html><body>nothing</body></html>").is_err());
    }

    #[test]
    fn extract_refresh_csrf_fails_on_empty_token() {
        assert!(extract_refresh_csrf(r#"<div id="1-name">  </div>"#).is_err());
    }

    #[test]
    fn cookie_info_envelope_decodes_refresh_flag() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginCookieInfo>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"refresh":true,"timestamp":1700000000000}}"#,
        )?
        .into_payload()?;

        assert!(payload.refresh);
        assert_eq!(payload.timestamp, 1_700_000_000_000);
        Ok(())
    }

    #[test]
    fn cookie_refresh_envelope_decodes_new_token() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginCookieRefreshData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"status":0,"message":"","refresh_token":"new-token"}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.status, 0);
        assert_eq!(payload.refresh_token, "new-token");
        Ok(())
    }

    #[test]
    fn cookie_refresh_endpoints_match_documented_urls() {
        assert_eq!(
            COOKIE_INFO_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/web/cookie/info"
        );
        assert_eq!(
            CORRESPOND_ENDPOINT_PREFIX,
            "https://www.bilibili.com/correspond/1/"
        );
        assert_eq!(
            COOKIE_REFRESH_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/web/cookie/refresh"
        );
        assert_eq!(
            CONFIRM_REFRESH_ENDPOINT,
            "https://passport.bilibili.com/x/passport-login/web/confirm/refresh"
        );
    }
}
