//! 新版评论区懒加载与对话树接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/comment)

use serde::{Deserialize, Serialize};

use crate::comment::CommentClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const WBI_MAIN_ENDPOINT: &str = "https://api.bilibili.com/x/v2/reply/wbi/main";
const DIALOG_CURSOR_ENDPOINT: &str = "https://api.bilibili.com/x/v2/reply/dialog/cursor";
const SUBJECT_INTERACTION_ENDPOINT: &str =
    "https://api.bilibili.com/x/v2/reply/subject/interaction-status";
const SUBJECT_MODIFY_ENDPOINT: &str = "https://api.bilibili.com/x/v2/reply/subject/modify";

/// 新版评论区的排序方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CommentMainMode {
    /// 仅按热度。
    HotOnly,
    /// 热度与时间混合。
    #[default]
    HotAndTime,
    /// 仅按时间。
    TimeOnly,
}

impl CommentMainMode {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::HotOnly => "3",
            Self::HotAndTime => "1",
            Self::TimeOnly => "2",
        }
    }
}

/// 懒加载分页游标。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommentMainCursor {
    /// 是否已到最后一页。
    #[serde(default)]
    pub is_end: bool,
    /// 是否为第一页。
    #[serde(default)]
    pub is_begin: bool,
    /// 下一页请求应携带的分页串。
    #[serde(default)]
    pub pagination_reply: Option<CommentPaginationReply>,
    /// 评论总数。
    #[serde(default)]
    pub all_count: Option<u64>,
    /// 排序模式。
    #[serde(default)]
    pub mode: i32,
}

/// 游标里的下一页偏移串。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommentPaginationReply {
    /// 下一页偏移量，作为 `pagination_str` 的 `offset` 使用。
    #[serde(default)]
    pub next_offset: String,
}

/// `/x/v2/reply/wbi/main` 返回的载荷。
///
/// 评论条目结构复杂且经常调整，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommentMainData {
    /// 分页游标。
    #[serde(default)]
    pub cursor: CommentMainCursor,
    /// 评论列表。
    #[serde(default)]
    pub replies: Option<Vec<serde_json::Value>>,
    /// 置顶评论。
    #[serde(default)]
    pub top_replies: Option<Vec<serde_json::Value>>,
}

/// `/x/v2/reply/dialog/cursor` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommentDialogData {
    /// 对话内的评论列表。
    #[serde(default)]
    pub replies: Option<Vec<serde_json::Value>>,
    /// 对话游标。
    #[serde(default)]
    pub cursor: Option<serde_json::Value>,
}

/// `/x/v2/reply/wbi/main` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommentMainParams {
    r#type: u32,
    oid: u64,
    mode: CommentMainMode,
    offset: Option<String>,
}

impl CommentMainParams {
    /// 创建新版评论区参数。
    ///
    /// `type` 是评论区类型代码，`oid` 是目标评论区 ID。
    ///
    /// # Errors
    ///
    /// 任一值为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(r#type: u32, oid: u64) -> BpiResult<Self> {
        if r#type == 0 {
            return Err(BpiError::invalid_parameter(
                "type",
                "value must be greater than zero",
            ));
        }
        if oid == 0 {
            return Err(BpiError::invalid_parameter(
                "oid",
                "value must be greater than zero",
            ));
        }

        Ok(Self {
            r#type,
            oid,
            mode: CommentMainMode::default(),
            offset: None,
        })
    }

    /// 设置排序方式。
    pub fn mode(mut self, mode: CommentMainMode) -> Self {
        self.mode = mode;
        self
    }

    /// 设置分页偏移量，来自上一页游标的
    /// [`CommentPaginationReply::next_offset`]。
    pub fn offset(mut self, offset: impl Into<String>) -> Self {
        self.offset = Some(offset.into());
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let pagination_str = match &self.offset {
            Some(offset) => {
                // offset 本身是 JSON 串，作为字符串值嵌入 pagination_str。
                format!(
                    r#"{{"offset":{}}}"#,
                    serde_json::Value::String(offset.clone())
                )
            }
            None => r#"{"offset":""}"#.to_string(),
        };

        vec![
            ("type", self.r#type.to_string()),
            ("oid", self.oid.to_string()),
            ("mode", self.mode.as_query_value().to_string()),
            ("pagination_str", pagination_str),
            ("plat", "1".to_string()),
            ("web_location", "1315875".to_string()),
        ]
    }
}

/// `/x/v2/reply/dialog/cursor` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentDialogParams {
    r#type: u32,
    oid: u64,
    root: u64,
    dialog: u64,
    size: u32,
}

impl CommentDialogParams {
    /// 创建对话树参数。
    ///
    /// `root` 是根评论 rpid，`dialog` 是对话树根 rpid。
    ///
    /// # Errors
    ///
    /// 任一 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(r#type: u32, oid: u64, root: u64, dialog: u64) -> BpiResult<Self> {
        for (field, value) in [
            ("type", u64::from(r#type)),
            ("oid", oid),
            ("root", root),
            ("dialog", dialog),
        ] {
            if value == 0 {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must be greater than zero",
                ));
            }
        }

        Ok(Self {
            r#type,
            oid,
            root,
            dialog,
            size: 20,
        })
    }

    /// 设置每页最大条数。
    ///
    /// # Errors
    ///
    /// 条数为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn size(mut self, size: u32) -> BpiResult<Self> {
        if size == 0 {
            return Err(BpiError::invalid_parameter(
                "size",
                "value must be greater than zero",
            ));
        }

        self.size = size;
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("type", self.r#type.to_string()),
            ("oid", self.oid.to_string()),
            ("root", self.root.to_string()),
            ("dialog", self.dialog.to_string()),
            ("size", self.size.to_string()),
        ]
    }
}

/// 评论区开关操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentSubjectAction {
    /// 开启评论精选。
    EnableSelection,
    /// 停止评论精选。
    DisableSelection,
    /// 关闭评论。
    Close,
    /// 恢复评论。
    Reopen,
}

impl CommentSubjectAction {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::EnableSelection => "1",
            Self::DisableSelection => "2",
            Self::Close => "3",
            Self::Reopen => "4",
        }
    }
}

/// `/x/v2/reply/subject/modify` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentSubjectModifyParams {
    r#type: u32,
    oid: u64,
    action: CommentSubjectAction,
}

impl CommentSubjectModifyParams {
    /// 创建评论区开关设置参数。
    ///
    /// # Errors
    ///
    /// 任一值为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(r#type: u32, oid: u64, action: CommentSubjectAction) -> BpiResult<Self> {
        if r#type == 0 || oid == 0 {
            return Err(BpiError::invalid_parameter(
                "oid",
                "type and oid must be non-zero",
            ));
        }

        Ok(Self {
            r#type,
            oid,
            action,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("oid", self.oid.to_string()),
            ("type", self.r#type.to_string()),
            ("action", self.action.as_form_value().to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

impl<'a> CommentClient<'a> {
    /// 获取新版懒加载评论区。
    pub async fn main(&self, params: CommentMainParams) -> BpiResult<CommentMainData> {
        let signed_params = self.client.sign_wbi_params(params.query_pairs()).await?;

        self.client
            .get(WBI_MAIN_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_params)
            .send_bpi_payload("comment.main")
            .await
    }

    /// 获取评论对话树。
    pub async fn dialog(&self, params: CommentDialogParams) -> BpiResult<CommentDialogData> {
        self.client
            .get(DIALOG_CURSOR_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("comment.dialog")
            .await
    }

    /// 查询评论区的互动状态（精选与开关，UP 主管理用）。
    pub async fn subject_interaction(&self, r#type: u32, oid: u64) -> BpiResult<serde_json::Value> {
        if r#type == 0 || oid == 0 {
            return Err(BpiError::invalid_parameter(
                "oid",
                "type and oid must be non-zero",
            ));
        }

        self.client
            .get(SUBJECT_INTERACTION_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("oid", oid.to_string()),
                ("type", r#type.to_string()),
                ("web_location", "333.1369".to_string()),
            ])
            .send_bpi_payload("comment.subject_interaction")
            .await
    }

    /// 修改评论区状态（精选/关闭评论，仅评论区 UP 主可用）。
    pub async fn subject_modify(&self, params: CommentSubjectModifyParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SUBJECT_MODIFY_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("comment.subject_modify")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn main_params_reject_zero_type() {
        assert!(CommentMainParams::new(0, 1).is_err());
    }

    #[test]
    fn main_params_serialize_empty_offset_by_default() -> BpiResult<()> {
        let params = CommentMainParams::new(1, 12345)?;

        assert!(
            params
                .query_pairs()
                .contains(&("pagination_str", r#"{"offset":""}"#.to_string()))
        );
        Ok(())
    }

    #[test]
    fn main_params_embed_offset_as_json_string() -> BpiResult<()> {
        let params = CommentMainParams::new(1, 12345)?.offset(r#"{"type":1}"#);

        assert!(
            params
                .query_pairs()
                .contains(&("pagination_str", r#"{"offset":"{\"type\":1}"}"#.to_string()))
        );
        Ok(())
    }

    #[test]
    fn main_params_serialize_mode_values() -> BpiResult<()> {
        let params = CommentMainParams::new(1, 12345)?.mode(CommentMainMode::TimeOnly);

        assert!(params.query_pairs().contains(&("mode", "2".to_string())));
        Ok(())
    }

    #[test]
    fn dialog_params_reject_zero_root() {
        assert!(CommentDialogParams::new(1, 12345, 0, 1).is_err());
    }

    #[test]
    fn dialog_params_serialize_all_ids() -> BpiResult<()> {
        let params = CommentDialogParams::new(1, 12345, 111, 222)?.size(10)?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("type", "1".to_string()),
                ("oid", "12345".to_string()),
                ("root", "111".to_string()),
                ("dialog", "222".to_string()),
                ("size", "10".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn main_envelope_decodes_cursor() -> BpiResult<()> {
        let payload = ApiEnvelope::<CommentMainData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"cursor":{"is_end":false,"is_begin":true,"pagination_reply":{"next_offset":"{\"type\":1}"},"all_count":42,"mode":3},"replies":[{}],"top_replies":[]}}"#,
        )?
        .into_payload()?;

        assert!(!payload.cursor.is_end);
        assert_eq!(payload.cursor.all_count, Some(42));
        assert_eq!(
            payload
                .cursor
                .pagination_reply
                .as_ref()
                .map(|reply| reply.next_offset.as_str()),
            Some(r#"{"type":1}"#)
        );
        Ok(())
    }

    #[test]
    fn main_envelope_tolerates_null_replies() -> BpiResult<()> {
        let payload = ApiEnvelope::<CommentMainData>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"cursor":{"is_end":true,"is_begin":false,"mode":3},"replies":null}}"#,
        )?
        .into_payload()?;

        assert!(payload.replies.is_none());
        Ok(())
    }

    #[test]
    fn comment_main_endpoints_match_documented_urls() {
        assert_eq!(
            WBI_MAIN_ENDPOINT,
            "https://api.bilibili.com/x/v2/reply/wbi/main"
        );
        assert_eq!(
            DIALOG_CURSOR_ENDPOINT,
            "https://api.bilibili.com/x/v2/reply/dialog/cursor"
        );
    }
}
