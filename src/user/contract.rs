//! B站用户老粉计划相关接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/user)

use crate::ids::{Aid, Mid};
use crate::user::UserClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const ADD_CONTRACT_ENDPOINT: &str = "https://api.bilibili.com/x/v1/contract/add_contract";
const ADD_MESSAGE_ENDPOINT: &str = "https://api.bilibili.com/x/v1/contract/add_message";

/// `/x/v1/contract/add_contract` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UserContractAddParams {
    aid: Aid,
    up_mid: Mid,
}

impl UserContractAddParams {
    /// 使用触发稿件与 UP 主 mid 创建参数。
    pub fn new(aid: Aid, up_mid: Mid) -> Self {
        Self { aid, up_mid }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("aid", self.aid.to_string()),
            ("up_mid", self.up_mid.to_string()),
            ("source", "pc_normal".to_string()),
            ("scene", "101".to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/v1/contract/add_message` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserContractMessageParams {
    up_mid: Mid,
    message: String,
}

impl UserContractMessageParams {
    /// 使用 UP 主 mid 与留言内容创建参数。
    ///
    /// # Errors
    ///
    /// 留言为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(up_mid: Mid, message: impl Into<String>) -> BpiResult<Self> {
        let message = message.into();
        if message.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "message",
                "message must not be empty",
            ));
        }

        Ok(Self { up_mid, message })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("up_mid", self.up_mid.to_string()),
            ("message", self.message.clone()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> UserClient<'a> {
    /// 加入 UP 主的老粉计划。
    pub async fn join_contract(&self, params: UserContractAddParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(ADD_CONTRACT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.join_contract")
            .await
            .map(|_| ())
    }

    /// 向 UP 主发送老粉计划留言。
    pub async fn send_contract_message(&self, params: UserContractMessageParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(ADD_MESSAGE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("user.send_contract_message")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_add_params_include_pc_source() -> BpiResult<()> {
        let params = UserContractAddParams::new(Aid::new(12345)?, Mid::new(1001)?);
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("source", "pc_normal".to_string())));
        assert!(form.contains(&("up_mid", "1001".to_string())));
        Ok(())
    }

    #[test]
    fn contract_message_params_reject_blank_message() -> BpiResult<()> {
        assert!(UserContractMessageParams::new(Mid::new(1001)?, "  ").is_err());
        Ok(())
    }

    #[test]
    fn contract_endpoints_match_documented_urls() {
        assert_eq!(
            ADD_CONTRACT_ENDPOINT,
            "https://api.bilibili.com/x/v1/contract/add_contract"
        );
        assert_eq!(
            ADD_MESSAGE_ENDPOINT,
            "https://api.bilibili.com/x/v1/contract/add_message"
        );
    }
}
