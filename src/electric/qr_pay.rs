//! 充电二维码支付与老版 B 币充电接口
//!
//! 参考 openapi `x_ugcpay_*` 与 PiliPlus 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::electric::ElectricClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const LEGACY_QUICK_PAY_ENDPOINT: &str = "https://api.bilibili.com/x/ugcpay/trade/elec/pay/quick";
const QR_CODE_CREATE_ENDPOINT: &str =
    "https://api.bilibili.com/x/ugcpay/web/v2/trade/elec/pay/qr_code/create";
const ORDER_STATUS_ENDPOINT: &str = "https://api.bilibili.com/x/ugcpay/trade/elec/pay/order/status";

/// `/x/ugcpay/web/v2/trade/elec/pay/qr_code/create` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectricQrCode {
    /// 用于生成二维码的 URL。
    #[serde(default)]
    pub qr_code_url: String,
    /// 扫码秘钥，用于轮询支付结果，有效期约 10 分钟。
    #[serde(default)]
    pub qr_token: String,
    /// 充电订单号。
    #[serde(default)]
    pub order_no: Option<String>,
}

/// `/x/ugcpay/trade/elec/pay/order/status` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectricOrderStatus {
    /// 支付状态。
    #[serde(default)]
    pub status: i32,
    /// 订单号。
    #[serde(default)]
    pub order_no: Option<String>,
    /// 留言 token。
    #[serde(default)]
    pub msg_token: Option<String>,
}

/// 充电来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElectricChargeSource {
    /// 从 UP 主空间充电。
    Up,
    /// 从稿件充电。
    Archive,
}

impl ElectricChargeSource {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Archive => "archive",
        }
    }
}

/// 充电请求共用参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElectricChargeParams {
    bp_num: u32,
    up_mid: u64,
    otype: ElectricChargeSource,
    oid: u64,
    is_bp_remains_prior: bool,
}

impl ElectricChargeParams {
    /// 创建充电参数。
    ///
    /// `bp_num` 是 B 币数量，允许范围 `2..=9999`；
    /// `oid` 为充电来源代码（UP 主 mid 或稿件 avid）。
    ///
    /// # Errors
    ///
    /// 数量超出范围或 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(bp_num: u32, up_mid: u64, otype: ElectricChargeSource, oid: u64) -> BpiResult<Self> {
        if !(2..=9999).contains(&bp_num) {
            return Err(BpiError::invalid_parameter(
                "bp_num",
                "value must be between 2 and 9999",
            ));
        }
        if up_mid == 0 {
            return Err(BpiError::invalid_parameter("up_mid", "id must be non-zero"));
        }
        if oid == 0 {
            return Err(BpiError::invalid_parameter("oid", "id must be non-zero"));
        }

        Ok(Self {
            bp_num,
            up_mid,
            otype,
            oid,
            is_bp_remains_prior: false,
        })
    }

    /// 优先扣除 B 币余额。
    pub fn bp_remains_prior(mut self, prior: bool) -> Self {
        self.is_bp_remains_prior = prior;
        self
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("bp_num", self.bp_num.to_string()),
            ("is_bp_remains_prior", self.is_bp_remains_prior.to_string()),
            ("up_mid", self.up_mid.to_string()),
            ("otype", self.otype.as_form_value().to_string()),
            ("oid", self.oid.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/ugcpay/trade/elec/pay/order/status` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElectricOrderStatusParams {
    qr_token: String,
}

impl ElectricOrderStatusParams {
    /// 使用扫码秘钥创建参数。
    ///
    /// # Errors
    ///
    /// 秘钥为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(qr_token: impl Into<String>) -> BpiResult<Self> {
        let qr_token = qr_token.into();
        if qr_token.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "qr_token",
                "token must not be empty",
            ));
        }

        Ok(Self { qr_token })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("qr_token", self.qr_token.clone())]
    }
}

impl<'a> ElectricClient<'a> {
    /// 使用老版接口以 B 币快速充电。
    ///
    /// 该接口属于消费类操作，会实际扣除 B 币。
    pub async fn legacy_quick_pay(
        &self,
        params: ElectricChargeParams,
    ) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;

        self.client
            .post(LEGACY_QUICK_PAY_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("electric.legacy_quick_pay")
            .await
    }

    /// 申请充电二维码与扫码秘钥（微信/支付宝支付）。
    pub async fn create_qr_code(&self, params: ElectricChargeParams) -> BpiResult<ElectricQrCode> {
        let csrf = self.client.csrf()?;

        self.client
            .post(QR_CODE_CREATE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("electric.create_qr_code")
            .await
    }

    /// 轮询扫码支付结果。
    pub async fn order_status(
        &self,
        params: ElectricOrderStatusParams,
    ) -> BpiResult<ElectricOrderStatus> {
        self.client
            .get(ORDER_STATUS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("electric.order_status")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_params_reject_out_of_range_bp_num() {
        assert!(ElectricChargeParams::new(1, 2, ElectricChargeSource::Up, 2).is_err());
        assert!(ElectricChargeParams::new(10_000, 2, ElectricChargeSource::Up, 2).is_err());
    }

    #[test]
    fn charge_params_serialize_source_values() -> BpiResult<()> {
        let params = ElectricChargeParams::new(20, 2, ElectricChargeSource::Archive, 12345)?
            .bp_remains_prior(true);
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("otype", "archive".to_string())));
        assert!(form.contains(&("is_bp_remains_prior", "true".to_string())));
        Ok(())
    }

    #[test]
    fn order_status_params_reject_blank_token() {
        assert!(ElectricOrderStatusParams::new("  ").is_err());
    }

    #[test]
    fn electric_pay_endpoints_match_documented_urls() {
        assert_eq!(
            LEGACY_QUICK_PAY_ENDPOINT,
            "https://api.bilibili.com/x/ugcpay/trade/elec/pay/quick"
        );
        assert_eq!(
            QR_CODE_CREATE_ENDPOINT,
            "https://api.bilibili.com/x/ugcpay/web/v2/trade/elec/pay/qr_code/create"
        );
        assert_eq!(
            ORDER_STATUS_ENDPOINT,
            "https://api.bilibili.com/x/ugcpay/trade/elec/pay/order/status"
        );
    }
}
