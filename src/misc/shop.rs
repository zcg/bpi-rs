//! 会员购（mall）空间小店接口
//!
//! 参考 PiliPlus `Api.spaceShop` 的实际调用参数。该接口位于
//! `mall.bilibili.com` 独立域名，使用 APP 公共参数与 APP 签名。

use crate::login::login_action::app_sms::AppSignParams;
use crate::misc::MiscClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const SPACE_SHOP_ENDPOINT: &str =
    "https://mall.bilibili.com/community-hub/small_shop/feed/tab/item";

/// 会员购 APP 公共参数固定值。
const MALL_STATISTICS: &str = r#"{"appId":169,"platform":3,"version":"8.43.0","abtest":""}"#;

/// `/community-hub/small_shop/feed/tab/item` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceShopParams {
    up_mid: u64,
    app_sign: AppSignParams,
    access_key: Option<String>,
}

impl SpaceShopParams {
    /// 使用目标用户 mid 与 APP 签名创建参数。
    ///
    /// # Errors
    ///
    /// mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(up_mid: u64, app_sign: AppSignParams) -> BpiResult<Self> {
        if up_mid == 0 {
            return Err(BpiError::invalid_parameter("up_mid", "id must be non-zero"));
        }

        Ok(Self {
            up_mid,
            app_sign,
            access_key: None,
        })
    }

    /// 附加 APP 登录 access_key（可选）。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("actionKey", "appkey".to_string()),
            ("build", "8430300".to_string()),
            ("mVersion", "309".to_string()),
            ("mallVersion", "8430300".to_string()),
            ("statistics", MALL_STATISTICS.to_string()),
            ("appkey", self.app_sign.appkey.clone()),
            ("ts", self.app_sign.ts.to_string()),
            ("sign", self.app_sign.sign.clone()),
        ];
        if let Some(access_key) = &self.access_key {
            pairs.push(("access_key", access_key.clone()));
        }
        pairs
    }

    fn json_body(&self) -> serde_json::Value {
        serde_json::json!({
            "upMid": self.up_mid.to_string(),
            "from": format!("cps_productTab_{}", self.up_mid),
            "msource": format!("cps_productTab_{}", self.up_mid),
            "searchAfter": 0,
            "pageSize": 8,
        })
    }
}

impl<'a> MiscClient<'a> {
    /// 获取用户空间中的会员购小店商品列表。
    pub async fn space_shop(&self, params: SpaceShopParams) -> BpiResult<serde_json::Value> {
        self.client
            .post(SPACE_SHOP_ENDPOINT)
            .with_user_agent()
            .query(&params.query_pairs())
            .json(&params.json_body())
            .send_bpi_payload("misc.space_shop")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_sign() -> BpiResult<AppSignParams> {
        AppSignParams::new("dfca71928277209b", 1_700_000_000, "signature")
    }

    #[test]
    fn space_shop_params_reject_zero_mid() -> BpiResult<()> {
        assert!(SpaceShopParams::new(0, app_sign()?).is_err());
        Ok(())
    }

    #[test]
    fn space_shop_params_include_mall_defaults() -> BpiResult<()> {
        let params = SpaceShopParams::new(1001, app_sign()?)?;
        let pairs = params.query_pairs();

        assert!(pairs.contains(&("actionKey", "appkey".to_string())));
        assert!(pairs.contains(&("mVersion", "309".to_string())));
        assert!(pairs.contains(&("appkey", "dfca71928277209b".to_string())));
        Ok(())
    }

    #[test]
    fn space_shop_body_uses_mid_sources() -> BpiResult<()> {
        let params = SpaceShopParams::new(1001, app_sign()?)?;
        let body = params.json_body();

        assert_eq!(body["upMid"], "1001");
        assert_eq!(body["from"], "cps_productTab_1001");
        assert_eq!(body["pageSize"], 8);
        Ok(())
    }

    #[test]
    fn space_shop_endpoint_matches_documented_url() {
        assert_eq!(
            SPACE_SHOP_ENDPOINT,
            "https://mall.bilibili.com/community-hub/small_shop/feed/tab/item"
        );
    }
}
