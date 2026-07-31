//! 会话管理、免打扰设置与私信举报接口
//!
//! 参考 PiliPlus `MsgHttp` 的实际调用参数。

use crate::message::MessageClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const REMOVE_SESSION_ENDPOINT: &str =
    "https://api.vc.bilibili.com/session_svr/v1/session_svr/remove_session";
const SET_TOP_ENDPOINT: &str = "https://api.vc.bilibili.com/session_svr/v1/session_svr/set_top";
const UPDATE_ACK_ENDPOINT: &str =
    "https://api.vc.bilibili.com/session_svr/v1/session_svr/update_ack";
const GET_SESSION_SS_ENDPOINT: &str =
    "https://api.vc.bilibili.com/link_setting/v1/link_setting/get_session_ss";
const GET_MSG_DND_ENDPOINT: &str =
    "https://api.vc.bilibili.com/link_setting/v1/link_setting/get_msg_dnd";
const SET_MSG_DND_ENDPOINT: &str =
    "https://api.vc.bilibili.com/link_setting/v1/link_setting/set_msg_dnd";
const SET_PUSH_SS_ENDPOINT: &str =
    "https://api.vc.bilibili.com/link_setting/v1/link_setting/set_push_ss";
const IM_REPORT_ENDPOINT: &str = "https://api.vc.bilibili.com/x/bplus/im/report/add";

/// 会话置顶或取消置顶。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionTopAction {
    /// 置顶。
    Top,
    /// 取消置顶。
    Untop,
}

impl SessionTopAction {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Top => "1",
            Self::Untop => "2",
        }
    }
}

/// 删除或置顶会话的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionTalkerParams {
    talker_id: u64,
}

impl SessionTalkerParams {
    /// 使用对方用户 mid 创建参数。
    ///
    /// # Errors
    ///
    /// mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(talker_id: u64) -> BpiResult<Self> {
        if talker_id == 0 {
            return Err(BpiError::invalid_parameter(
                "talker_id",
                "id must be non-zero",
            ));
        }

        Ok(Self { talker_id })
    }

    fn remove_form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("talker_id", self.talker_id.to_string()),
            ("session_type", "1".to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }

    fn top_form_pairs(&self, csrf: &str, action: SessionTopAction) -> Vec<(&'static str, String)> {
        vec![
            ("talker_id", self.talker_id.to_string()),
            ("session_type", "1".to_string()),
            ("op_type", action.as_form_value().to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }

    fn ack_query_pairs(&self, csrf: &str, ack_seqno: u64) -> Vec<(&'static str, String)> {
        vec![
            ("talker_id", self.talker_id.to_string()),
            ("session_type", "1".to_string()),
            ("ack_seqno", ack_seqno.to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 免打扰设置参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MsgDndParams {
    own_uid: u64,
    dnd_uid: u64,
    setting: bool,
}

impl MsgDndParams {
    /// 使用当前用户 mid 与对方 mid 创建参数。
    ///
    /// # Errors
    ///
    /// 任一 mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(own_uid: u64, dnd_uid: u64, setting: bool) -> BpiResult<Self> {
        if own_uid == 0 || dnd_uid == 0 {
            return Err(BpiError::invalid_parameter(
                "uid",
                "own_uid and dnd_uid must be non-zero",
            ));
        }

        Ok(Self {
            own_uid,
            dnd_uid,
            setting,
        })
    }

    fn set_form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("uid", self.own_uid.to_string()),
            ("setting", u8::from(self.setting).to_string()),
            ("dnd_uid", self.dnd_uid.to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }

    fn get_query_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("own_uid", self.own_uid.to_string()),
            ("uids_str", self.dnd_uid.to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 会话推送设置参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionPushParams {
    talker_uid: u64,
    setting: bool,
}

impl SessionPushParams {
    /// 使用对方 mid 与推送开关创建参数。
    ///
    /// # Errors
    ///
    /// mid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(talker_uid: u64, setting: bool) -> BpiResult<Self> {
        if talker_uid == 0 {
            return Err(BpiError::invalid_parameter(
                "talker_uid",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            talker_uid,
            setting,
        })
    }

    fn set_form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("setting", u8::from(self.setting).to_string()),
            ("talker_uid", self.talker_uid.to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }

    fn get_query_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("talker_uid", self.talker_uid.to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 私信举报参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImReportParams {
    accused_uid: u64,
    reason_type: u32,
    reason_desc: String,
    msg_key: String,
}

impl ImReportParams {
    /// 创建私信举报参数。
    ///
    /// `msg_key` 是待举报消息的 key。
    ///
    /// # Errors
    ///
    /// 任一必填字段为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        accused_uid: u64,
        reason_type: u32,
        reason_desc: impl Into<String>,
        msg_key: impl Into<String>,
    ) -> BpiResult<Self> {
        if accused_uid == 0 {
            return Err(BpiError::invalid_parameter(
                "accused_uid",
                "id must be non-zero",
            ));
        }
        if reason_type == 0 {
            return Err(BpiError::invalid_parameter(
                "reason_type",
                "value must be greater than zero",
            ));
        }
        let reason_desc = reason_desc.into();
        let msg_key = msg_key.into();
        if reason_desc.trim().is_empty() || msg_key.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "reason_desc",
                "reason_desc and msg_key must not be empty",
            ));
        }

        Ok(Self {
            accused_uid,
            reason_type,
            reason_desc,
            msg_key,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("biz_code", "4".to_string()),
            ("accused_uid", self.accused_uid.to_string()),
            ("object_id", self.accused_uid.to_string()),
            ("reason_type", self.reason_type.to_string()),
            ("reason_desc", self.reason_desc.clone()),
            ("module", "604".to_string()),
            (
                "comment",
                serde_json::json!({ "group_id": 0, "msg_key": self.msg_key }).to_string(),
            ),
            ("extra", r#"{"msg_keys":[]}"#.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> MessageClient<'a> {
    /// 删除会话（WBI 签名表单）。
    pub async fn remove_session(&self, params: SessionTalkerParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_form = self
            .client
            .sign_wbi_params(params.remove_form_pairs(&csrf))
            .await?;

        self.client
            .post(REMOVE_SESSION_ENDPOINT)
            .with_bilibili_headers()
            .form(&signed_form)
            .send_bpi_optional_payload::<serde_json::Value>("message.remove_session")
            .await
            .map(|_| ())
    }

    /// 置顶或取消置顶会话（WBI 签名表单）。
    pub async fn set_session_top(
        &self,
        params: SessionTalkerParams,
        action: SessionTopAction,
    ) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_form = self
            .client
            .sign_wbi_params(params.top_form_pairs(&csrf, action))
            .await?;

        self.client
            .post(SET_TOP_ENDPOINT)
            .with_bilibili_headers()
            .form(&signed_form)
            .send_bpi_optional_payload::<serde_json::Value>("message.set_session_top")
            .await
            .map(|_| ())
    }

    /// 将会话消息标记为已读（WBI 签名 query）。
    pub async fn ack_session(&self, params: SessionTalkerParams, ack_seqno: u64) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_query = self
            .client
            .sign_wbi_params(params.ack_query_pairs(&csrf, ack_seqno))
            .await?;

        self.client
            .get(UPDATE_ACK_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_query)
            .send_bpi_optional_payload::<serde_json::Value>("message.ack_session")
            .await
            .map(|_| ())
    }

    /// 查询会话推送与关注设置。
    pub async fn session_ss(&self, params: SessionPushParams) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;

        self.client
            .get(GET_SESSION_SS_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.get_query_pairs(&csrf))
            .send_bpi_payload("message.session_ss")
            .await
    }

    /// 设置会话推送开关。
    pub async fn set_session_push(&self, params: SessionPushParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SET_PUSH_SS_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.set_form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("message.set_session_push")
            .await
            .map(|_| ())
    }

    /// 查询与某用户的免打扰设置。
    pub async fn msg_dnd(&self, params: MsgDndParams) -> BpiResult<serde_json::Value> {
        let csrf = self.client.csrf()?;

        self.client
            .get(GET_MSG_DND_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.get_query_pairs(&csrf))
            .send_bpi_payload("message.msg_dnd")
            .await
    }

    /// 设置与某用户的免打扰开关。
    pub async fn set_msg_dnd(&self, params: MsgDndParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SET_MSG_DND_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.set_form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("message.set_msg_dnd")
            .await
            .map(|_| ())
    }

    /// 举报私信消息。
    pub async fn report_im(&self, params: ImReportParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(IM_REPORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("message.report_im")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn talker_params_reject_zero_id() {
        assert!(SessionTalkerParams::new(0).is_err());
    }

    #[test]
    fn talker_params_include_web_defaults() -> BpiResult<()> {
        let params = SessionTalkerParams::new(1001)?;
        let form = params.remove_form_pairs("csrf-token");

        assert!(form.contains(&("session_type", "1".to_string())));
        assert!(form.contains(&("mobi_app", "web".to_string())));
        assert!(form.contains(&("csrf_token", "csrf-token".to_string())));
        Ok(())
    }

    #[test]
    fn top_action_maps_to_op_type() {
        assert_eq!(SessionTopAction::Top.as_form_value(), "1");
        assert_eq!(SessionTopAction::Untop.as_form_value(), "2");
    }

    #[test]
    fn msg_dnd_params_reject_zero_uid() {
        assert!(MsgDndParams::new(0, 2, true).is_err());
    }

    #[test]
    fn report_params_build_comment_json() -> BpiResult<()> {
        let params = ImReportParams::new(1001, 1, "spam", "msg-key")?;
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("biz_code", "4".to_string())));
        assert!(
            form.iter()
                .any(|(key, value)| *key == "comment" && value.contains("msg-key"))
        );
        Ok(())
    }

    #[test]
    fn session_endpoints_match_documented_urls() {
        assert_eq!(
            REMOVE_SESSION_ENDPOINT,
            "https://api.vc.bilibili.com/session_svr/v1/session_svr/remove_session"
        );
        assert_eq!(
            UPDATE_ACK_ENDPOINT,
            "https://api.vc.bilibili.com/session_svr/v1/session_svr/update_ack"
        );
        assert_eq!(
            GET_MSG_DND_ENDPOINT,
            "https://api.vc.bilibili.com/link_setting/v1/link_setting/get_msg_dnd"
        );
        assert_eq!(
            IM_REPORT_ENDPOINT,
            "https://api.vc.bilibili.com/x/bplus/im/report/add"
        );
    }
}
