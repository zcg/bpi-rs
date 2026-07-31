//! 个人中心日志、实名认证与账号安全查询接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/login/member_center.md)

use serde::{Deserialize, Serialize};

use crate::login::LoginClient;
use crate::{BilibiliRequest, BpiResult};

const COIN_LOG_ENDPOINT: &str = "https://api.bilibili.com/x/member/web/coin/log";
const EXP_LOG_ENDPOINT: &str = "https://api.bilibili.com/x/member/web/exp/log";
const MORAL_LOG_ENDPOINT: &str = "https://api.bilibili.com/x/member/web/moral/log";
const REALNAME_STATUS_ENDPOINT: &str = "https://api.bilibili.com/x/member/realname/status";
const REALNAME_APPLY_STATUS_ENDPOINT: &str =
    "https://api.bilibili.com/x/member/realname/apply/status";
const ACCOUNT_SAFE_ENDPOINT: &str = "https://passport.bilibili.com/web/site/user/info";

/// 硬币或经验的单条变化记录。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginLogEntry {
    /// 变化时间文本。
    #[serde(default)]
    pub time: String,
    /// 变化量。
    #[serde(default)]
    pub delta: i64,
    /// 变化说明。
    #[serde(default)]
    pub reason: String,
}

/// `/x/member/web/coin/log` 与 `/x/member/web/exp/log` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginChangeLog {
    /// 变化记录列表。
    #[serde(default)]
    pub list: Vec<LoginLogEntry>,
    /// 记录条数。
    #[serde(default)]
    pub count: u64,
}

/// `/x/member/web/moral/log` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginMoralLog {
    /// 当前节操值。
    #[serde(default)]
    pub moral: i64,
    /// 变化记录列表，Bilibili 未公开条目结构，保留原始值。
    #[serde(default)]
    pub list: Vec<serde_json::Value>,
    /// 记录条数。
    #[serde(default)]
    pub count: u64,
}

/// `/x/member/realname/status` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LoginRealnameStatus {
    /// 实名认证状态，`1` 表示已认证。
    #[serde(default)]
    pub status: i32,
}

/// 账号绑定情况。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginAccountBindInfo {
    /// 脱敏后的手机号。
    #[serde(default)]
    pub hide_tel: String,
    /// 脱敏后的邮箱。
    #[serde(default)]
    pub hide_mail: String,
    /// 是否绑定手机号。
    #[serde(default)]
    pub bind_tel: bool,
    /// 是否绑定邮箱。
    #[serde(default)]
    pub bind_mail: bool,
    /// 手机号是否已验证。
    #[serde(default)]
    pub tel_verify: bool,
    /// 邮箱是否已验证。
    #[serde(default)]
    pub mail_verify: bool,
    /// 是否未设置密码。
    #[serde(default)]
    pub unneeded_check: bool,
    /// 是否已实名认证。
    #[serde(default)]
    pub realname_certified: bool,
}

/// 账号安全评分。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginAccountSafeInfo {
    /// 账号安全等级。
    #[serde(default, rename = "Score")]
    pub score: i32,
    /// 新版账号安全等级。
    #[serde(default)]
    pub score_new: i32,
    /// 当前密码强度等级。
    #[serde(default)]
    pub pwd_level: i32,
    /// 当前密码是否安全。
    #[serde(default)]
    pub security: bool,
}

/// 第三方账号绑定情况。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginAccountSnsInfo {
    /// 是否绑定微博。
    #[serde(default)]
    pub weibo_bind: i32,
    /// 是否绑定 QQ。
    #[serde(default)]
    pub qq_bind: i32,
    /// 是否绑定微信。
    #[serde(default)]
    pub wechat_bind: i32,
}

/// `/web/site/user/info` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginAccountSafe {
    /// 账号绑定情况。
    #[serde(default)]
    pub account_info: Option<LoginAccountBindInfo>,
    /// 账号安全评分。
    #[serde(default)]
    pub account_safe: Option<LoginAccountSafeInfo>,
    /// 第三方绑定情况。
    #[serde(default)]
    pub account_sns: Option<LoginAccountSnsInfo>,
}

impl<'a> LoginClient<'a> {
    /// 查询当前账号的硬币变化记录。
    pub async fn coin_log(&self) -> BpiResult<LoginChangeLog> {
        self.client
            .get(COIN_LOG_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.coin_log")
            .await
    }

    /// 查询当前账号最近一周的经验记录。
    pub async fn exp_log(&self) -> BpiResult<LoginChangeLog> {
        self.client
            .get(EXP_LOG_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("web_location", "333.33")])
            .send_bpi_payload("login.exp_log")
            .await
    }

    /// 查询当前账号最近一周的节操记录。
    pub async fn moral_log(&self) -> BpiResult<LoginMoralLog> {
        self.client
            .get(MORAL_LOG_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("web_location", "333.33")])
            .send_bpi_payload("login.moral_log")
            .await
    }

    /// 查询当前账号的实名认证状态。
    pub async fn realname_status(&self) -> BpiResult<LoginRealnameStatus> {
        self.client
            .get(REALNAME_STATUS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.realname_status")
            .await
    }

    /// 查询当前账号的实名认证详细信息。
    ///
    /// Bilibili 未公开完整字段结构，保留原始值。
    pub async fn realname_apply_status(&self) -> BpiResult<Option<serde_json::Value>> {
        self.client
            .get(REALNAME_APPLY_STATUS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_optional_payload("login.realname_apply_status")
            .await
    }

    /// 查询当前账号的安全情况。
    pub async fn account_safe(&self) -> BpiResult<LoginAccountSafe> {
        self.client
            .get(ACCOUNT_SAFE_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("login.account_safe")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn coin_log_envelope_decodes_entries() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginChangeLog>::from_slice(
            r#"{"code":0,"message":"0","ttl":1,"data":{"list":[{"time":"2026-01-01 00:00:00","delta":1,"reason":"登录奖励"}],"count":1}}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.count, 1);
        assert_eq!(payload.list[0].delta, 1);
        Ok(())
    }

    #[test]
    fn moral_log_envelope_decodes_default_moral() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginMoralLog>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"moral":70,"list":[],"count":0}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.moral, 70);
        assert!(payload.list.is_empty());
        Ok(())
    }

    #[test]
    fn realname_status_envelope_decodes_flag() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginRealnameStatus>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"status":1}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload, LoginRealnameStatus { status: 1 });
        Ok(())
    }

    #[test]
    fn account_safe_envelope_decodes_uppercase_score_field() -> BpiResult<()> {
        let payload = ApiEnvelope::<LoginAccountSafe>::from_slice(
            br#"{"code":0,"data":{"account_info":{"hide_tel":"138****0000","hide_mail":"","bind_tel":true,"bind_mail":false,"tel_verify":true,"mail_verify":false,"unneeded_check":false,"realname_certified":true},"account_safe":{"Score":90,"score_new":95,"pwd_level":2,"security":true},"account_sns":{"weibo_bind":0,"qq_bind":1,"wechat_bind":0}}}"#,
        )?
        .into_payload()?;

        let safe = payload.account_safe.expect("account_safe should decode");
        assert_eq!(safe.score, 90);
        assert_eq!(safe.score_new, 95);

        let info = payload.account_info.expect("account_info should decode");
        assert!(info.bind_tel && info.realname_certified);
        Ok(())
    }

    #[test]
    fn member_log_endpoints_match_documented_urls() {
        assert_eq!(
            COIN_LOG_ENDPOINT,
            "https://api.bilibili.com/x/member/web/coin/log"
        );
        assert_eq!(
            EXP_LOG_ENDPOINT,
            "https://api.bilibili.com/x/member/web/exp/log"
        );
        assert_eq!(
            MORAL_LOG_ENDPOINT,
            "https://api.bilibili.com/x/member/web/moral/log"
        );
        assert_eq!(
            REALNAME_STATUS_ENDPOINT,
            "https://api.bilibili.com/x/member/realname/status"
        );
        assert_eq!(
            ACCOUNT_SAFE_ENDPOINT,
            "https://passport.bilibili.com/web/site/user/info"
        );
    }
}
