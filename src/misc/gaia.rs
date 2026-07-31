//! 风控验证（Gaia vGate）与动态未读入口接口
//!
//! 参考 PiliPlus `ValidateHttp` 与 `Api.getUnreadDynamic` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::misc::MiscClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const GAIA_VGATE_REGISTER_ENDPOINT: &str = "https://api.bilibili.com/x/gaia-vgate/v1/register";
const GAIA_VGATE_VALIDATE_ENDPOINT: &str = "https://api.bilibili.com/x/gaia-vgate/v1/validate";
const EX_CLIMB_WUZHI_ENDPOINT: &str =
    "https://api.bilibili.com/x/internal/gaia-gateway/ExClimbWuzhi";
const DYNAMIC_ENTRANCE_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/dynamic/entrance";

/// `/x/web-interface/dynamic/entrance` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicEntrance {
    /// 未读动态数。
    #[serde(default)]
    pub update_info: Option<serde_json::Value>,
    /// 最新动态发布者头像。
    #[serde(default)]
    pub icon_info: Option<serde_json::Value>,
}

/// `/x/gaia-vgate/v1/register` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GaiaVgateRegisterParams {
    v_voucher: String,
}

impl GaiaVgateRegisterParams {
    /// 使用触发风控的接口返回的 `v_voucher` 创建参数。
    ///
    /// # Errors
    ///
    /// 凭证为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(v_voucher: impl Into<String>) -> BpiResult<Self> {
        let v_voucher = v_voucher.into();
        if v_voucher.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "v_voucher",
                "voucher must not be empty",
            ));
        }

        Ok(Self { v_voucher })
    }

    fn form_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("v_voucher", self.v_voucher.clone())]
    }
}

/// `/x/gaia-vgate/v1/validate` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GaiaVgateValidateParams {
    challenge: String,
    seccode: String,
    token: String,
    validate: String,
}

impl GaiaVgateValidateParams {
    /// 使用极验结果与注册 token 创建参数。
    ///
    /// # Errors
    ///
    /// 任一字段为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        challenge: impl Into<String>,
        seccode: impl Into<String>,
        token: impl Into<String>,
        validate: impl Into<String>,
    ) -> BpiResult<Self> {
        let params = Self {
            challenge: challenge.into(),
            seccode: seccode.into(),
            token: token.into(),
            validate: validate.into(),
        };

        for (field, value) in [
            ("challenge", &params.challenge),
            ("seccode", &params.seccode),
            ("token", &params.token),
            ("validate", &params.validate),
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
}

/// 激活 buvid3 的风控 payload 构造器。
///
/// 固定键：
/// - `3064=1`
/// - `39c8=333.1387.fp.risk`
/// - `3c43.adca=Linux`
/// - `3c43.bfe9=<随机 PNG base64 末尾 50 字符>`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GaiaActivateBuvidPayload {
    bfe9_tail: String,
}

impl GaiaActivateBuvidPayload {
    /// 创建激活 payload。
    ///
    /// `bfe9_tail` 是随机 PNG base64 字符串的末尾 50 个字符，
    /// 由调用方生成（SDK 不生成随机图片指纹）。
    ///
    /// # Errors
    ///
    /// 末尾指纹为空或长度不为 50 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(bfe9_tail: impl Into<String>) -> BpiResult<Self> {
        let bfe9_tail = bfe9_tail.into();
        if bfe9_tail.chars().count() != 50 {
            return Err(BpiError::invalid_parameter(
                "bfe9",
                "tail must be exactly 50 characters",
            ));
        }

        Ok(Self { bfe9_tail })
    }

    /// 序列化为接口要求的 JSON 字符串。
    pub fn to_payload_json(&self) -> String {
        serde_json::json!({
            "3064": 1,
            "39c8": "333.1387.fp.risk",
            "3c43.adca": "Linux",
            "3c43.bfe9": self.bfe9_tail,
        })
        .to_string()
    }
}

impl<'a> MiscClient<'a> {
    /// 激活 buvid3 风控指纹。
    ///
    /// 该接口在客户端启动阶段调用，不校验响应内容。
    pub async fn activate_buvid(&self, payload: &GaiaActivateBuvidPayload) -> BpiResult<()> {
        self.client
            .post(EX_CLIMB_WUZHI_ENDPOINT)
            .with_bilibili_headers()
            .json(&serde_json::json!({ "payload": payload.to_payload_json() }))
            .send_bpi_optional_payload::<serde_json::Value>("misc.activate_buvid")
            .await
            .map(|_| ())
    }

    /// 注册风控验证会话，返回极验 challenge/gt/token 等注册信息。
    ///
    /// 结构随风控策略变化，保留原始 JSON。
    pub async fn gaia_vgate_register(
        &self,
        params: GaiaVgateRegisterParams,
    ) -> BpiResult<serde_json::Value> {
        let request = self.client.post(GAIA_VGATE_REGISTER_ENDPOINT);
        let request = match self.client.csrf() {
            Ok(csrf) => request.query(&[("csrf", csrf.as_str())]),
            Err(_) => request,
        };

        request
            .with_bilibili_headers()
            .form(&params.form_pairs())
            .send_bpi_payload("misc.gaia_vgate_register")
            .await
    }

    /// 提交极验结果完成风控校验，通过后原请求可重放。
    pub async fn gaia_vgate_validate(
        &self,
        params: GaiaVgateValidateParams,
    ) -> BpiResult<serde_json::Value> {
        let request = self.client.post(GAIA_VGATE_VALIDATE_ENDPOINT);
        let request = match self.client.csrf() {
            Ok(csrf) => request.query(&[("csrf", csrf.as_str())]),
            Err(_) => request,
        };

        request
            .with_bilibili_headers()
            .json(&params)
            .send_bpi_payload("misc.gaia_vgate_validate")
            .await
    }

    /// 获取首页动态入口的未读提示。
    pub async fn dynamic_entrance(&self) -> BpiResult<DynamicEntrance> {
        self.client
            .get(DYNAMIC_ENTRANCE_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("alfrdid", ""), ("web_location", "333.1007")])
            .send_bpi_payload("misc.dynamic_entrance")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_params_reject_blank_voucher() {
        assert!(GaiaVgateRegisterParams::new("  ").is_err());
    }

    #[test]
    fn register_params_serialize_voucher() -> BpiResult<()> {
        let params = GaiaVgateRegisterParams::new("voucher-123")?;

        assert_eq!(
            params.form_pairs(),
            vec![("v_voucher", "voucher-123".to_string())]
        );
        Ok(())
    }

    #[test]
    fn validate_params_reject_empty_fields() {
        assert!(GaiaVgateValidateParams::new("", "s", "t", "v").is_err());
        assert!(GaiaVgateValidateParams::new("c", "s", "t", "").is_err());
    }

    #[test]
    fn validate_params_serialize_as_json() -> BpiResult<()> {
        let params = GaiaVgateValidateParams::new("c", "s", "t", "v")?;
        let json = serde_json::to_value(&params)?;

        assert_eq!(json["challenge"], "c");
        assert_eq!(json["token"], "t");
        Ok(())
    }

    #[test]
    fn gaia_endpoints_match_documented_urls() {
        assert_eq!(
            GAIA_VGATE_REGISTER_ENDPOINT,
            "https://api.bilibili.com/x/gaia-vgate/v1/register"
        );
        assert_eq!(
            GAIA_VGATE_VALIDATE_ENDPOINT,
            "https://api.bilibili.com/x/gaia-vgate/v1/validate"
        );
        assert_eq!(
            DYNAMIC_ENTRANCE_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/dynamic/entrance"
        );
    }
}
