//! 消息中心扩展接口：@ 我的、收到的赞、未读数与系统通知
//!
//! 参考 PiliPlus `MsgHttp` 的实际调用参数。

use serde::{Deserialize, Serialize};

use crate::message::client::MessageClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const MSGFEED_UNREAD_ENDPOINT: &str = "https://api.bilibili.com/x/msgfeed/unread";
const MSGFEED_AT_ENDPOINT: &str = "https://api.bilibili.com/x/msgfeed/at";
const MSGFEED_LIKE_ENDPOINT: &str = "https://api.bilibili.com/x/msgfeed/like";
const MSGFEED_LIKE_DETAIL_ENDPOINT: &str = "https://api.bilibili.com/x/msgfeed/like_detail";
const MSGFEED_DEL_ENDPOINT: &str = "https://api.bilibili.com/x/msgfeed/del";
const MSGFEED_NOTICE_ENDPOINT: &str = "https://api.bilibili.com/x/msgfeed/notice";
const SYS_NOTIFY_ENDPOINT: &str = "https://message.bilibili.com/x/sys-msg/query_notify_list";
const SYS_UPDATE_CURSOR_ENDPOINT: &str = "https://message.bilibili.com/x/sys-msg/update_cursor";
const SYS_DEL_ENDPOINT: &str = "https://message.bilibili.com/x/sys-msg/del_notify_list";

/// `/x/msgfeed/unread` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageFeedUnread {
    /// @ 我的未读数。
    #[serde(default)]
    pub at: u64,
    /// 收到的赞未读数。
    #[serde(default)]
    pub like: u64,
    /// 回复我的未读数。
    #[serde(default)]
    pub reply: u64,
    /// 系统消息未读数。
    #[serde(default)]
    pub sys_msg: u64,
    /// 全部未读数。
    #[serde(default)]
    pub chat: u64,
}

/// 消息中心分页游标。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageFeedCursor {
    /// 是否已到末尾。
    #[serde(default)]
    pub is_end: bool,
    /// 游标 ID。
    #[serde(default)]
    pub id: u64,
    /// 游标时间戳。
    #[serde(default)]
    pub time: i64,
}

/// `/x/msgfeed/at` 返回的载荷。
///
/// 条目结构复杂且随版本调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageAtFeed {
    /// 分页游标。
    #[serde(default)]
    pub cursor: MessageFeedCursor,
    /// @ 消息条目。
    #[serde(default)]
    pub items: Vec<serde_json::Value>,
}

/// `/x/msgfeed/like` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageLikeFeed {
    /// 最新点赞。
    #[serde(default)]
    pub latest: Option<MessageLikeGroup>,
    /// 历史累计点赞。
    #[serde(default)]
    pub total: Option<MessageLikeGroup>,
}

/// 收到的赞的一组条目。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MessageLikeGroup {
    /// 分页游标。
    #[serde(default)]
    pub cursor: MessageFeedCursor,
    /// 点赞消息条目。
    #[serde(default)]
    pub items: Vec<serde_json::Value>,
}

/// 系统通知条目。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageSysNotify {
    /// 通知 ID。
    pub id: u64,
    /// 通知标题。
    #[serde(default)]
    pub title: String,
    /// 通知正文。
    #[serde(default)]
    pub content: String,
    /// 发送时间文本。
    #[serde(default)]
    pub time_at: String,
    /// 分页游标。
    #[serde(default)]
    pub cursor: u64,
    /// 通知类型。
    #[serde(default, rename = "type")]
    pub kind: i32,
}

/// 消息中心游标翻页参数，用于 @ 我的与收到的赞。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MessageFeedParams {
    cursor_id: Option<u64>,
    cursor_time: Option<i64>,
}

impl MessageFeedParams {
    /// 创建第一页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 使用上一页游标翻页。
    pub fn after(mut self, cursor: &MessageFeedCursor) -> Self {
        self.cursor_id = Some(cursor.id);
        self.cursor_time = Some(cursor.time);
        self
    }

    fn query_pairs(&self, time_key: &'static str) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(id) = self.cursor_id {
            pairs.push(("id", id.to_string()));
        }
        if let Some(time) = self.cursor_time {
            pairs.push((time_key, time.to_string()));
        }
        pairs.extend([
            ("platform", "web".to_string()),
            ("mobi_app", "web".to_string()),
            ("build", "0".to_string()),
            ("web_location", "333.40164".to_string()),
        ]);
        pairs
    }
}

/// 点赞消息详情参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageLikeDetailParams {
    card_id: u64,
    page: u32,
    last_mid: u64,
}

impl MessageLikeDetailParams {
    /// 创建点赞详情参数。
    ///
    /// `card_id` 是点赞消息卡片 ID。
    ///
    /// # Errors
    ///
    /// 卡片 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(card_id: u64) -> BpiResult<Self> {
        if card_id == 0 {
            return Err(BpiError::invalid_parameter(
                "card_id",
                "id must be non-zero",
            ));
        }

        Ok(Self {
            card_id,
            page: 1,
            last_mid: 0,
        })
    }

    /// 指定页码。
    ///
    /// # Errors
    ///
    /// 页码为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn page(mut self, page: u32) -> BpiResult<Self> {
        if page == 0 {
            return Err(BpiError::invalid_parameter("pn", "page must be positive"));
        }

        self.page = page;
        Ok(self)
    }

    /// 指定上一页最后一个用户的 mid，首页为 0。
    pub fn last_mid(mut self, last_mid: u64) -> Self {
        self.last_mid = last_mid;
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("card_id", self.card_id.to_string()),
            ("pn", self.page.to_string()),
            ("last_mid", self.last_mid.to_string()),
            ("platform", "web".to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("web_location", "333.40164".to_string()),
        ]
    }
}

/// 消息中心通知状态设置参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageNoticeParams {
    kind: MessageFeedKind,
    id: u64,
    notice_state: bool,
}

impl MessageNoticeParams {
    /// 创建消息通知开关参数。
    ///
    /// # Errors
    ///
    /// 消息 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(kind: MessageFeedKind, id: u64, notice_state: bool) -> BpiResult<Self> {
        if id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }

        Ok(Self {
            kind,
            id,
            notice_state,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("mobi_app", "web".to_string()),
            ("platform", "web".to_string()),
            ("tp", self.kind.as_form_value().to_string()),
            ("id", self.id.to_string()),
            ("notice_state", u8::from(self.notice_state).to_string()),
            ("build", "0".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 删除系统通知参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSysDeleteParams {
    ids: Vec<u64>,
}

impl MessageSysDeleteParams {
    /// 创建删除系统通知参数。
    ///
    /// # Errors
    ///
    /// 通知 ID 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(ids: impl IntoIterator<Item = u64>) -> BpiResult<Self> {
        let ids: Vec<u64> = ids.into_iter().collect();
        if ids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "ids",
                "at least one id is required",
            ));
        }

        Ok(Self { ids })
    }

    fn json_body(&self, csrf: &str) -> serde_json::Value {
        serde_json::json!({
            "csrf": csrf,
            "ids": self.ids,
        })
    }
}

/// 消息中心删除消息的类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageFeedKind {
    /// 收到的赞。
    Like,
    /// 回复我的。
    Reply,
    /// @ 我的。
    At,
}

impl MessageFeedKind {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Like => "0",
            Self::Reply => "1",
            Self::At => "2",
        }
    }
}

/// `/x/msgfeed/del` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageFeedDeleteParams {
    kind: MessageFeedKind,
    id: u64,
}

impl MessageFeedDeleteParams {
    /// 创建删除单条消息的参数。
    ///
    /// # Errors
    ///
    /// 消息 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(kind: MessageFeedKind, id: u64) -> BpiResult<Self> {
        if id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }

        Ok(Self { kind, id })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("tp", self.kind.as_form_value().to_string()),
            ("id", self.id.to_string()),
            ("build", "0".to_string()),
            ("mobi_app", "web".to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/sys-msg/query_notify_list` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MessageSysNotifyParams {
    cursor: Option<u64>,
}

impl MessageSysNotifyParams {
    /// 创建第一页参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 使用上一页最后一条通知的 `cursor` 翻页。
    pub fn cursor(mut self, cursor: u64) -> Self {
        self.cursor = Some(cursor);
        self
    }

    fn query_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();
        if let Some(cursor) = self.cursor {
            pairs.push(("cursor", cursor.to_string()));
        }
        pairs.extend([
            ("csrf", csrf.to_string()),
            ("page_size", "20".to_string()),
            ("mobi_app", "web".to_string()),
            ("build", "0".to_string()),
            ("web_location", "333.40164".to_string()),
        ]);
        pairs
    }
}

impl<'a> MessageClient<'a> {
    /// 获取消息中心各分类未读数。
    pub async fn feed_unread(&self) -> BpiResult<MessageFeedUnread> {
        self.client
            .get(MSGFEED_UNREAD_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("build", "0"),
                ("mobi_app", "web"),
                ("web_location", "333.40164"),
            ])
            .send_bpi_payload("message.feed_unread")
            .await
    }

    /// 获取 @ 我的消息列表。
    pub async fn at_feed(&self, params: MessageFeedParams) -> BpiResult<MessageAtFeed> {
        self.client
            .get(MSGFEED_AT_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs("at_time"))
            .send_bpi_payload("message.at_feed")
            .await
    }

    /// 获取收到的赞消息列表。
    pub async fn like_feed(&self, params: MessageFeedParams) -> BpiResult<MessageLikeFeed> {
        self.client
            .get(MSGFEED_LIKE_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs("like_time"))
            .send_bpi_payload("message.like_feed")
            .await
    }

    /// 删除消息中心的单条消息。
    pub async fn delete_feed_item(&self, params: MessageFeedDeleteParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(MSGFEED_DEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("message.delete_feed_item")
            .await
            .map(|_| ())
    }

    /// 获取系统通知列表。
    pub async fn sys_notify_list(
        &self,
        params: MessageSysNotifyParams,
    ) -> BpiResult<Vec<MessageSysNotify>> {
        let csrf = self.client.csrf()?;

        self.client
            .get(SYS_NOTIFY_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs(&csrf))
            .send_bpi_payload("message.sys_notify_list")
            .await
    }

    /// 将系统通知标记为已读。
    ///
    /// `cursor` 是最新一条系统通知的 `cursor` 值。
    pub async fn sys_notify_mark_read(&self, cursor: u64) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .get(SYS_UPDATE_CURSOR_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str()), ("cursor", &cursor.to_string())])
            .send_bpi_optional_payload::<serde_json::Value>("message.sys_notify_mark_read")
            .await
            .map(|_| ())
    }

    /// 获取单条点赞消息的点赞人列表。
    pub async fn like_detail(
        &self,
        params: MessageLikeDetailParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(MSGFEED_LIKE_DETAIL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("message.like_detail")
            .await
    }

    /// 设置单条消息的通知状态（开启或关闭）。
    pub async fn set_feed_notice(&self, params: MessageNoticeParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(MSGFEED_NOTICE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("message.set_feed_notice")
            .await
            .map(|_| ())
    }

    /// 删除系统通知。
    pub async fn delete_sys_notify(&self, params: MessageSysDeleteParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SYS_DEL_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("mobi_app", "android"), ("csrf", csrf.as_str())])
            .json(&params.json_body(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("message.delete_sys_notify")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn feed_params_start_without_cursor() {
        let pairs = MessageFeedParams::new().query_pairs("at_time");

        assert!(!pairs.iter().any(|(key, _)| *key == "id"));
        assert!(pairs.contains(&("web_location", "333.40164".to_string())));
    }

    #[test]
    fn feed_params_carry_cursor_when_paging() {
        let cursor = MessageFeedCursor {
            is_end: false,
            id: 42,
            time: 1_700_000_000,
        };
        let pairs = MessageFeedParams::new()
            .after(&cursor)
            .query_pairs("like_time");

        assert!(pairs.contains(&("id", "42".to_string())));
        assert!(pairs.contains(&("like_time", "1700000000".to_string())));
    }

    #[test]
    fn delete_params_reject_zero_id() {
        assert!(MessageFeedDeleteParams::new(MessageFeedKind::Like, 0).is_err());
    }

    #[test]
    fn delete_params_map_kind_to_tp() -> BpiResult<()> {
        let params = MessageFeedDeleteParams::new(MessageFeedKind::At, 7)?;

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("tp", "2".to_string()))
        );
        Ok(())
    }

    #[test]
    fn feed_unread_envelope_decodes_counts() -> BpiResult<()> {
        let payload = ApiEnvelope::<MessageFeedUnread>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"at":1,"like":2,"reply":3,"sys_msg":4,"chat":0}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.reply, 3);
        assert_eq!(payload.sys_msg, 4);
        Ok(())
    }

    #[test]
    fn like_feed_envelope_decodes_groups() -> BpiResult<()> {
        let payload = ApiEnvelope::<MessageLikeFeed>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"latest":{"cursor":{"is_end":true,"id":1,"time":1},"items":[{}]},"total":{"cursor":{"is_end":false,"id":2,"time":2},"items":[]}}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.latest.map(|group| group.items.len()), Some(1));
        assert_eq!(payload.total.map(|group| group.cursor.id), Some(2));
        Ok(())
    }

    #[test]
    fn sys_notify_envelope_decodes_top_level_array() -> BpiResult<()> {
        let payload = ApiEnvelope::<Vec<MessageSysNotify>>::from_slice(
            r#"{"code":0,"message":"0","ttl":1,"data":[{"id":1,"title":"公告","content":"正文","time_at":"2026-01-01","cursor":100,"type":1}]}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0].cursor, 100);
        Ok(())
    }

    #[test]
    fn message_feed_endpoints_match_documented_urls() {
        assert_eq!(
            MSGFEED_UNREAD_ENDPOINT,
            "https://api.bilibili.com/x/msgfeed/unread"
        );
        assert_eq!(MSGFEED_AT_ENDPOINT, "https://api.bilibili.com/x/msgfeed/at");
        assert_eq!(
            MSGFEED_LIKE_ENDPOINT,
            "https://api.bilibili.com/x/msgfeed/like"
        );
        assert_eq!(
            MSGFEED_DEL_ENDPOINT,
            "https://api.bilibili.com/x/msgfeed/del"
        );
        assert_eq!(
            SYS_NOTIFY_ENDPOINT,
            "https://message.bilibili.com/x/sys-msg/query_notify_list"
        );
        assert_eq!(
            SYS_UPDATE_CURSOR_ENDPOINT,
            "https://message.bilibili.com/x/sys-msg/update_cursor"
        );
    }
}
