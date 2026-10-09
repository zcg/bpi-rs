//! 私信会话：会话列表与消息记录读取，以及会话管理、免打扰设置与私信举报接口。
//!
//! 读取接口每次只拉取一页，不自动翻页或确认已读；写操作参考 PiliPlus `MsgHttp` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::message::MessageClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

pub(crate) const SESSIONS_ENDPOINT: &str =
    "https://api.vc.bilibili.com/session_svr/v1/session_svr/get_sessions";
pub(crate) const SESSION_MESSAGES_ENDPOINT: &str =
    "https://api.vc.bilibili.com/svr_sync/v1/svr_sync/fetch_session_msgs";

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

/// 会话分类。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MessageSessionListType {
    /// 用户与系统会话，不含未关注用户分类。
    UserAndSystem,
    /// 未关注用户会话。
    Unfollowed,
    /// 全部会话；实测可能忽略 end_ts，调用方必须检查游标前进。
    #[default]
    All,
}

impl MessageSessionListType {
    fn query_value(self) -> &'static str {
        match self {
            Self::UserAndSystem => "1",
            Self::Unfollowed => "2",
            Self::All => "4",
        }
    }
}

/// 会话列表参数，默认包含未关注用户。时间游标单位为微秒。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSessionsParams {
    session_type: MessageSessionListType,
    size: u32,
    begin_ts: Option<u64>,
    end_ts: Option<u64>,
}

impl Default for MessageSessionsParams {
    fn default() -> Self {
        Self {
            session_type: MessageSessionListType::All,
            size: 100,
            begin_ts: None,
            end_ts: None,
        }
    }
}

impl MessageSessionsParams {
    pub fn new() -> Self {
        Self::default()
    }

    /// 选择会话分类。需要历史分页时可分别查询用户/系统与未关注用户。
    pub fn with_session_type(mut self, session_type: MessageSessionListType) -> Self {
        self.session_type = session_type;
        self
    }

    /// 每页 1 到 100 条会话。
    pub fn with_size(mut self, size: u32) -> BpiResult<Self> {
        self.size = validate_size(size)?;
        Ok(self)
    }

    /// 只读取此时间之后更新的会话，单位为微秒。
    pub fn with_begin_ts(mut self, timestamp: u64) -> BpiResult<Self> {
        self.begin_ts = Some(positive("begin_ts", timestamp)?);
        Ok(self)
    }

    /// 读取更早一页，使用上一页最小 session_ts（微秒），并检查服务端是否推进。
    pub fn with_end_ts(mut self, timestamp: u64) -> BpiResult<Self> {
        self.end_ts = Some(positive("end_ts", timestamp)?);
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("session_type", self.session_type.query_value().into()),
            ("sort_rule", "2".into()),
            ("size", self.size.to_string()),
            ("mobi_app", "web".into()),
            ("group_fold", "0".into()),
            ("unfollow_fold", "0".into()),
        ];
        if let Some(value) = self.begin_ts {
            pairs.push(("begin_ts", value.to_string()));
        }
        if let Some(value) = self.end_ts {
            pairs.push(("end_ts", value.to_string()));
        }
        pairs
    }
}

/// 单个用户私信记录参数。游标为消息序列号，不是时间戳。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSessionMessagesParams {
    talker_id: u64,
    size: u32,
    begin_seqno: Option<u64>,
    end_seqno: Option<u64>,
}

impl MessageSessionMessagesParams {
    pub fn new(talker_id: u64) -> BpiResult<Self> {
        Ok(Self {
            talker_id: positive("talker_id", talker_id)?,
            size: 100,
            begin_seqno: None,
            end_seqno: None,
        })
    }

    pub fn with_size(mut self, size: u32) -> BpiResult<Self> {
        self.size = validate_size(size)?;
        Ok(self)
    }

    /// 只读取此序列号之后的消息。
    pub fn with_begin_seqno(mut self, seqno: u64) -> BpiResult<Self> {
        self.begin_seqno = Some(positive("begin_seqno", seqno)?);
        Ok(self)
    }

    /// 读取更早一页，使用上一页最小序列号。
    pub fn with_end_seqno(mut self, seqno: u64) -> BpiResult<Self> {
        self.end_seqno = Some(positive("end_seqno", seqno)?);
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("talker_id", self.talker_id.to_string()),
            ("session_type", "1".into()),
            ("size", self.size.to_string()),
            ("mobi_app", "web".into()),
        ];
        if let Some(value) = self.begin_seqno {
            pairs.push(("begin_seqno", value.to_string()));
        }
        if let Some(value) = self.end_seqno {
            pairs.push(("end_seqno", value.to_string()));
        }
        pairs
    }
}

fn positive(field: &'static str, value: u64) -> BpiResult<u64> {
    if value == 0 {
        return Err(BpiError::invalid_parameter(field, "value must be non-zero"));
    }
    Ok(value)
}

fn validate_size(size: u32) -> BpiResult<u32> {
    if !(1..=100).contains(&size) {
        return Err(BpiError::invalid_parameter(
            "size",
            "value must be between 1 and 100",
        ));
    }
    Ok(size)
}

/// 会话列表。空列表在实测响应中为 null。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessageSessionsData {
    pub session_list: Option<Vec<MessageSession>>,
    pub has_more: u32,
    pub is_address_list_empty: u32,
    pub anti_disturb_cleaning: bool,
    pub show_level: bool,
}

/// 会话的稳定私信字段；账号标签和特殊系统卡片仍由服务端扩展。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessageSession {
    pub talker_id: u64,
    pub session_type: u32,
    /// 微秒时间戳，供下一页 end_ts 使用。
    pub session_ts: u64,
    pub top_ts: u64,
    pub ack_seqno: u64,
    pub ack_ts: u64,
    pub max_seqno: u64,
    pub unread_count: u32,
    pub system_msg_type: u32,
    pub is_follow: u32,
    pub is_dnd: u32,
    /// 无最近消息的会话可返回 null。
    pub last_msg: Option<MessagePrivateMessage>,
}

/// 消息记录。空页 messages 为 null，保留服务端分页边界。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessageSessionMessagesData {
    pub messages: Option<Vec<MessagePrivateMessage>>,
    pub has_more: u32,
    pub min_seqno: u64,
    pub max_seqno: u64,
}

/// 私信消息。content 是嵌套 JSON 字符串，未知 msg_type 原样保留。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MessagePrivateMessage {
    pub sender_uid: u64,
    pub receiver_id: u64,
    pub receiver_type: u32,
    pub msg_type: u32,
    pub content: String,
    pub msg_seqno: u64,
    pub msg_key: u64,
    /// 秒时间戳，与会话 session_ts 的微秒单位不同。
    pub timestamp: u64,
    pub msg_status: u32,
    pub msg_source: u32,
    pub at_uids: Option<Vec<u64>>,
    /// 历史消息中此字段缺失。
    pub new_face_version: Option<u32>,
    pub notify_code: String,
}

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
    /// 获取一页全部会话（private-read），不会确认已读。
    ///
    /// ```no_run
    /// # async fn example(client: &bpi_rs::BpiClient) -> bpi_rs::BpiResult<()> {
    /// let page = client.message().sessions(bpi_rs::message::MessageSessionsParams::new()).await?;
    /// for session in page.session_list.unwrap_or_default() {
    ///     let params = bpi_rs::message::MessageSessionMessagesParams::new(session.talker_id)?;
    ///     let _messages = client.message().session_messages(params).await?;
    /// }
    /// # Ok(()) }
    /// ```
    pub async fn sessions(&self, params: MessageSessionsParams) -> BpiResult<MessageSessionsData> {
        self.client
            .get(SESSIONS_ENDPOINT)
            .query(&params.query_pairs())
            .send_bpi_payload("message.sessions")
            .await
    }

    /// 获取一页用户私信（private-read），保持服务端顺序，不自动翻页或标记已读。
    pub async fn session_messages(
        &self,
        params: MessageSessionMessagesParams,
    ) -> BpiResult<MessageSessionMessagesData> {
        self.client
            .get(SESSION_MESSAGES_ENDPOINT)
            .query(&params.query_pairs())
            .send_bpi_payload("message.session_messages")
            .await
    }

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
