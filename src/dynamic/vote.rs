//! 投票、预约与新版动态管理接口
//!
//! 参考 PiliPlus `Api.voteInfo` / `Api.doVote` / `Api.dynReserve` /
//! `Api.removeDynamic` / `Api.setTopDyn` 等实际调用参数。

use serde::{Deserialize, Serialize};

use crate::dynamic::DynamicClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const VOTE_INFO_ENDPOINT: &str = "https://api.bilibili.com/x/vote/vote_info";
const DO_VOTE_ENDPOINT: &str = "https://api.bilibili.com/x/vote/do_vote";
const OPERATE_REMOVE_ENDPOINT: &str = "https://api.bilibili.com/x/dynamic/feed/operate/remove";
const DYN_RESERVE_ENDPOINT: &str = "https://api.bilibili.com/x/dynamic/feed/reserve/click";
const SPACE_RESERVE_ENDPOINT: &str = "https://api.bilibili.com/x/space/reserve";
const SPACE_RESERVE_CANCEL_ENDPOINT: &str = "https://api.bilibili.com/x/space/reserve/cancel";
const DYNAMIC_REPORT_ENDPOINT: &str = "https://api.bilibili.com/x/dynamic/feed/dynamic_report/add";
const TOPIC_RCMD_ENDPOINT: &str = "https://api.bilibili.com/x/topic/web/dynamic/rcmd";
const EDIT_DYN_ENDPOINT: &str = "https://api.bilibili.com/x/dynamic/feed/edit/dyn";
const PRIVATE_PUB_SETTING_ENDPOINT: &str =
    "https://api.bilibili.com/x/dynamic/feed/dyn/private_pub_setting";
const VOTE_CREATE_ENDPOINT: &str = "https://api.bilibili.com/x/vote/create";
const VOTE_UPDATE_ENDPOINT: &str = "https://api.bilibili.com/x/vote/update";
const FOLLOWEE_VOTES_ENDPOINT: &str =
    "https://api.vc.bilibili.com/vote_svr/v1/vote_svr/followee_votes";
const RESERVE_CREATE_ENDPOINT: &str = "https://api.bilibili.com/x/new-reserve/up/reserve/create";
const RESERVE_UPDATE_ENDPOINT: &str = "https://api.bilibili.com/x/new-reserve/up/reserve/update";
const RESERVE_INFO_ENDPOINT: &str = "https://api.bilibili.com/x/new-reserve/up/reserve/info";

/// `/x/vote/vote_info` 返回的载荷。
///
/// 选项结构随投票类型变化，保留原始 JSON。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DynamicVoteInfo {
    /// 投票详情。
    #[serde(default)]
    pub vote_info: Option<serde_json::Value>,
}

/// `/x/vote/vote_info` 与 `/x/vote/do_vote` 共用的投票 ID 校验。
fn validate_vote_id(vote_id: u64) -> BpiResult<()> {
    if vote_id == 0 {
        return Err(BpiError::invalid_parameter(
            "vote_id",
            "id must be non-zero",
        ));
    }
    Ok(())
}

/// `/x/vote/do_vote` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DynamicDoVoteParams {
    vote_id: u64,
    votes: Vec<u32>,
    anonymity: bool,
}

impl DynamicDoVoteParams {
    /// 创建投票参数。
    ///
    /// `votes` 是选项序号列表（从 1 开始）。
    ///
    /// # Errors
    ///
    /// 投票 ID 为 0 或选项为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(vote_id: u64, votes: impl IntoIterator<Item = u32>) -> BpiResult<Self> {
        validate_vote_id(vote_id)?;
        let votes: Vec<u32> = votes.into_iter().collect();
        if votes.is_empty() || votes.contains(&0) {
            return Err(BpiError::invalid_parameter(
                "votes",
                "at least one 1-based option index is required",
            ));
        }

        Ok(Self {
            vote_id,
            votes,
            anonymity: false,
        })
    }

    /// 匿名投票。
    pub fn anonymity(mut self, anonymity: bool) -> Self {
        self.anonymity = anonymity;
        self
    }

    fn json_body(&self, csrf: &str) -> serde_json::Value {
        serde_json::json!({
            "vote_id": self.vote_id,
            "votes": self.votes,
            "anonymity": self.anonymity,
            "csrf": csrf,
        })
    }
}

/// 新版动态删除参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicRemoveParams {
    dyn_id_str: String,
}

impl DynamicRemoveParams {
    /// 使用动态 ID 字符串创建参数。
    ///
    /// # Errors
    ///
    /// ID 为空或含非数字字符时返回 [`BpiError::InvalidParameter`]。
    pub fn new(dyn_id_str: impl Into<String>) -> BpiResult<Self> {
        let dyn_id_str = dyn_id_str.into();
        let trimmed = dyn_id_str.trim();
        if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
            return Err(BpiError::invalid_parameter(
                "dyn_id_str",
                "id must be numeric",
            ));
        }

        Ok(Self {
            dyn_id_str: trimmed.to_string(),
        })
    }

    fn json_body(&self) -> serde_json::Value {
        serde_json::json!({ "dyn_id_str": self.dyn_id_str })
    }
}

/// 动态预约按钮操作类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicReserveAction {
    /// 预约。
    Reserve,
    /// 取消预约。
    Cancel,
}

impl DynamicReserveAction {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Reserve => "1",
            Self::Cancel => "2",
        }
    }
}

/// `/x/dynamic/feed/reserve/click` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicReserveParams {
    reserve_id: u64,
    action: DynamicReserveAction,
}

impl DynamicReserveParams {
    /// 使用预约 ID 与操作类型创建参数。
    ///
    /// # Errors
    ///
    /// 预约 ID 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(reserve_id: u64, action: DynamicReserveAction) -> BpiResult<Self> {
        if reserve_id == 0 {
            return Err(BpiError::invalid_parameter(
                "reserve_id",
                "id must be non-zero",
            ));
        }

        Ok(Self { reserve_id, action })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("reserve_id", self.reserve_id.to_string()),
            ("cur_btn_status", self.action.as_form_value().to_string()),
            ("csrf", csrf.to_string()),
        ]
    }

    fn space_form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("sid", self.reserve_id.to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// 动态内容分段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicContentSegment {
    /// 分段文本。
    pub raw_text: String,
}

impl DynamicContentSegment {
    /// 创建纯文本分段。
    pub fn text(raw_text: impl Into<String>) -> Self {
        Self {
            raw_text: raw_text.into(),
        }
    }

    fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "raw_text": self.raw_text,
            "type": 1,
            "biz_id": "",
        })
    }
}

/// 编辑动态的场景。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicEditScene {
    /// 纯文本。
    Text,
    /// 带图。
    WithPics,
    /// 转发。
    Repost,
}

impl DynamicEditScene {
    fn as_value(self) -> u8 {
        match self {
            Self::Text => 1,
            Self::WithPics => 2,
            Self::Repost => 4,
        }
    }
}

/// 编辑动态时的评论选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicCommentOption {
    /// 允许评论。
    Open,
    /// 关闭评论。
    Close,
    /// 精选评论。
    Choose,
}

/// `/x/dynamic/feed/edit/dyn` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicEditParams {
    dyn_id_str: String,
    contents: Vec<DynamicContentSegment>,
    scene: DynamicEditScene,
    comment_option: DynamicCommentOption,
    private_pub: bool,
    upload_id: String,
    repost_dyn_id: Option<String>,
}

impl DynamicEditParams {
    /// 创建编辑动态参数。
    ///
    /// `upload_id` 形如 `<mid>_<秒级时间戳>_<四位随机数>`，
    /// 与发布动态使用的规则一致。
    ///
    /// # Errors
    ///
    /// 动态 ID 或 upload_id 为空、内容分段为空时返回
    /// [`BpiError::InvalidParameter`]。
    pub fn new(
        dyn_id_str: impl Into<String>,
        contents: impl IntoIterator<Item = DynamicContentSegment>,
        scene: DynamicEditScene,
        upload_id: impl Into<String>,
    ) -> BpiResult<Self> {
        let dyn_id_str = dyn_id_str.into();
        let upload_id = upload_id.into();
        let contents: Vec<DynamicContentSegment> = contents.into_iter().collect();

        if dyn_id_str.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "dyn_id_str",
                "id must not be empty",
            ));
        }
        if upload_id.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "upload_id",
                "upload id must not be empty",
            ));
        }
        if contents.is_empty() {
            return Err(BpiError::invalid_parameter(
                "contents",
                "at least one content segment is required",
            ));
        }

        Ok(Self {
            dyn_id_str,
            contents,
            scene,
            comment_option: DynamicCommentOption::Open,
            private_pub: false,
            upload_id,
            repost_dyn_id: None,
        })
    }

    /// 设置评论选项。
    pub fn comment_option(mut self, option: DynamicCommentOption) -> Self {
        self.comment_option = option;
        self
    }

    /// 私密发布编辑结果。
    pub fn private_pub(mut self, private_pub: bool) -> Self {
        self.private_pub = private_pub;
        self
    }

    /// 编辑转发动态时指定被转发的动态 ID。
    pub fn repost_dyn_id(mut self, repost_dyn_id: impl Into<String>) -> Self {
        self.repost_dyn_id = Some(repost_dyn_id.into());
        self
    }

    fn json_body(&self) -> serde_json::Value {
        let mut dyn_req = serde_json::json!({
            "content": {
                "contents": self.contents.iter().map(DynamicContentSegment::to_json).collect::<Vec<_>>(),
            },
            "scene": self.scene.as_value(),
            "upload_id": self.upload_id,
            "meta": {
                "app_meta": {
                    "from": "create.dynamic.web",
                    "mobi_app": "web",
                }
            },
        });

        let mut option = serde_json::Map::new();
        option.insert(
            "private_pub".to_string(),
            serde_json::json!(u8::from(self.private_pub)),
        );
        match self.comment_option {
            DynamicCommentOption::Open => {}
            DynamicCommentOption::Close => {
                option.insert("close_comment".to_string(), serde_json::json!(1));
            }
            DynamicCommentOption::Choose => {
                option.insert("up_choose_comment".to_string(), serde_json::json!(1));
            }
        }
        dyn_req["option"] = serde_json::Value::Object(option);

        serde_json::json!({
            "dyn_req": dyn_req,
            "dyn_id_str": self.dyn_id_str,
        })
    }

    fn signed_query_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("platform", "web".to_string()),
            ("csrf", csrf.to_string()),
            (
                "x-bili-device-req-json",
                r#"{"platform":"web","device":"pc","spmid":"333.1368"}"#.to_string(),
            ),
            ("w_dyn_req.upload_id", self.upload_id.clone()),
            (
                "w_dyn_req.meta",
                r#"{"app_meta":{"from":"create.dynamic.web","mobi_app":"web"}}"#.to_string(),
            ),
        ];
        if let Some(repost_dyn_id) = &self.repost_dyn_id {
            pairs.push(("web_repost_src.dyn_id_str", repost_dyn_id.clone()));
        }
        pairs
    }
}

/// 创建或更新投票的参数。
///
/// `vote_info` 为完整投票配置 JSON，结构见 Bilibili 投票接口文档；
/// SDK 不拆分字段，由调用方构造。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicVoteMutationParams {
    vote_info: serde_json::Value,
}

impl DynamicVoteMutationParams {
    /// 使用投票配置 JSON 创建参数。
    ///
    /// # Errors
    ///
    /// 配置不是对象时返回 [`BpiError::InvalidParameter`]。
    pub fn new(vote_info: serde_json::Value) -> BpiResult<Self> {
        if !vote_info.is_object() {
            return Err(BpiError::invalid_parameter(
                "vote_info",
                "vote info must be a JSON object",
            ));
        }

        Ok(Self { vote_info })
    }

    fn json_body(&self) -> serde_json::Value {
        serde_json::json!({ "vote_info": self.vote_info })
    }
}

/// 创建或更新预约的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicReserveMutationParams {
    title: String,
    live_plan_start_time: i64,
    id: Option<u64>,
}

impl DynamicReserveMutationParams {
    /// 创建预约参数。
    ///
    /// `live_plan_start_time` 是计划开始时间的秒级时间戳。
    ///
    /// # Errors
    ///
    /// 标题为空或开始时间为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn create(title: impl Into<String>, live_plan_start_time: i64) -> BpiResult<Self> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "title",
                "title must not be empty",
            ));
        }
        if live_plan_start_time <= 0 {
            return Err(BpiError::invalid_parameter(
                "live_plan_start_time",
                "start time must be positive",
            ));
        }

        Ok(Self {
            title,
            live_plan_start_time,
            id: None,
        })
    }

    /// 更新已有预约时指定预约 sid。
    ///
    /// # Errors
    ///
    /// sid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn update(title: impl Into<String>, live_plan_start_time: i64, id: u64) -> BpiResult<Self> {
        if id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }

        Self::create(title, live_plan_start_time).map(|mut params| {
            params.id = Some(id);
            params
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("type", "2".to_string()),
            ("sub_type", "0".to_string()),
            ("from", "1".to_string()),
            ("title", self.title.clone()),
            (
                "live_plan_start_time",
                self.live_plan_start_time.to_string(),
            ),
        ];
        if let Some(id) = self.id {
            pairs.push(("id", id.to_string()));
        }
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }
}

/// `/x/new-reserve/up/reserve/info` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicReserveInfoParams {
    id: u64,
}

impl DynamicReserveInfoParams {
    /// 使用预约 sid 创建参数。
    ///
    /// # Errors
    ///
    /// sid 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(id: u64) -> BpiResult<Self> {
        if id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }

        Ok(Self { id })
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![
            ("from", "1".to_string()),
            ("id", self.id.to_string()),
            ("web_location", "333.1365".to_string()),
        ]
    }
}

/// `/x/dynamic/feed/dyn/private_pub_setting` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicPrivatePubParams {
    private_pub: bool,
}

impl DynamicPrivatePubParams {
    /// 设置动态默认可见性。
    pub fn new(private_pub: bool) -> Self {
        Self { private_pub }
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("private_pub", u8::from(self.private_pub).to_string()),
            ("csrf", csrf.to_string()),
        ]
    }
}

/// `/x/dynamic/feed/dynamic_report/add` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicReportParams {
    dyn_id_str: String,
    reason_type: u32,
    reason_desc: Option<String>,
}

impl DynamicReportParams {
    /// 创建动态举报参数。
    ///
    /// # Errors
    ///
    /// 动态 ID 非数字或举报类型为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(dyn_id_str: impl Into<String>, reason_type: u32) -> BpiResult<Self> {
        let dyn_id_str = dyn_id_str.into();
        let trimmed = dyn_id_str.trim();
        if trimmed.is_empty() || !trimmed.chars().all(|ch| ch.is_ascii_digit()) {
            return Err(BpiError::invalid_parameter(
                "dyn_id_str",
                "id must be numeric",
            ));
        }
        if reason_type == 0 {
            return Err(BpiError::invalid_parameter(
                "reason_type",
                "value must be greater than zero",
            ));
        }

        Ok(Self {
            dyn_id_str: trimmed.to_string(),
            reason_type,
            reason_desc: None,
        })
    }

    /// 补充举报描述。
    pub fn reason_desc(mut self, reason_desc: impl Into<String>) -> Self {
        self.reason_desc = Some(reason_desc.into());
        self
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("dyn_id_str", self.dyn_id_str.clone()),
            ("reason_type", self.reason_type.to_string()),
        ];
        if let Some(reason_desc) = &self.reason_desc {
            pairs.push(("reason_desc", reason_desc.clone()));
        }
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }
}

impl<'a> DynamicClient<'a> {
    /// 获取投票详情。
    pub async fn vote_info(&self, vote_id: u64) -> BpiResult<DynamicVoteInfo> {
        validate_vote_id(vote_id)?;

        self.client
            .get(VOTE_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("vote_id", vote_id.to_string())])
            .send_bpi_payload("dynamic.vote_info")
            .await
    }

    /// 参与投票。
    pub async fn do_vote(&self, params: DynamicDoVoteParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(DO_VOTE_ENDPOINT)
            .with_bilibili_headers()
            .json(&params.json_body(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.do_vote")
            .await
            .map(|_| ())
    }

    /// 使用新版接口删除动态。
    pub async fn remove(&self, params: DynamicRemoveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(OPERATE_REMOVE_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .json(&params.json_body())
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.remove")
            .await
            .map(|_| ())
    }

    /// 点击动态中的预约按钮（预约或取消预约）。
    pub async fn reserve_click(&self, params: DynamicReserveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(DYN_RESERVE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.reserve_click")
            .await
            .map(|_| ())
    }

    /// 在用户空间预约活动或直播。
    pub async fn space_reserve(&self, params: DynamicReserveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SPACE_RESERVE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.space_form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.space_reserve")
            .await
            .map(|_| ())
    }

    /// 取消用户空间预约。
    pub async fn space_reserve_cancel(&self, params: DynamicReserveParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(SPACE_RESERVE_CANCEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.space_form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.space_reserve_cancel")
            .await
            .map(|_| ())
    }

    /// 举报动态。
    pub async fn report(&self, params: DynamicReportParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(DYNAMIC_REPORT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.report")
            .await
            .map(|_| ())
    }

    /// 获取发布动态时的推荐话题。
    pub async fn topic_recommendations(&self) -> BpiResult<serde_json::Value> {
        self.client
            .get(TOPIC_RCMD_ENDPOINT)
            .with_bilibili_headers()
            .query(&[
                ("source", "Web"),
                ("page_size", "25"),
                ("web_location", "333.1365"),
            ])
            .send_bpi_payload("dynamic.topic_recommendations")
            .await
    }

    /// 编辑已发布的动态。
    pub async fn edit(&self, params: DynamicEditParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_query = self
            .client
            .sign_wbi_params(params.signed_query_pairs(&csrf))
            .await?;

        self.client
            .post(EDIT_DYN_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_query)
            .json(&params.json_body())
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.edit")
            .await
            .map(|_| ())
    }

    /// 设置动态默认可见性（私密或公开发布）。
    pub async fn set_private_pub(&self, params: DynamicPrivatePubParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(PRIVATE_PUB_SETTING_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("dynamic.set_private_pub")
            .await
            .map(|_| ())
    }

    /// 创建投票，返回新投票 ID。
    pub async fn create_vote(&self, params: DynamicVoteMutationParams) -> BpiResult<u64> {
        let csrf = self.client.csrf()?;

        let value: serde_json::Value = self
            .client
            .post(VOTE_CREATE_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .json(&params.json_body())
            .send_bpi_payload("dynamic.create_vote")
            .await?;

        value
            .get("vote_id")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| BpiError::parse("vote_id 缺失"))
    }

    /// 更新投票。
    pub async fn update_vote(&self, params: DynamicVoteMutationParams) -> BpiResult<u64> {
        let csrf = self.client.csrf()?;

        let value: serde_json::Value = self
            .client
            .post(VOTE_UPDATE_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("csrf", csrf.as_str())])
            .json(&params.json_body())
            .send_bpi_payload("dynamic.update_vote")
            .await?;

        value
            .get("vote_id")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| BpiError::parse("vote_id 缺失"))
    }

    /// 查询关注者中参与某投票的记录。
    pub async fn followee_votes(&self, vote_id: u64) -> BpiResult<serde_json::Value> {
        validate_vote_id(vote_id)?;

        self.client
            .get(FOLLOWEE_VOTES_ENDPOINT)
            .with_bilibili_headers()
            .query(&[("vote_id", vote_id.to_string())])
            .send_bpi_payload("dynamic.followee_votes")
            .await
    }

    /// 创建直播或活动预约，返回预约 sid。
    pub async fn create_reserve(&self, params: DynamicReserveMutationParams) -> BpiResult<u64> {
        let csrf = self.client.csrf()?;

        let value: serde_json::Value = self
            .client
            .post(RESERVE_CREATE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("dynamic.create_reserve")
            .await?;

        value
            .get("sid")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| BpiError::parse("sid 缺失"))
    }

    /// 更新预约。
    pub async fn update_reserve(&self, params: DynamicReserveMutationParams) -> BpiResult<u64> {
        let csrf = self.client.csrf()?;

        let value: serde_json::Value = self
            .client
            .post(RESERVE_UPDATE_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("dynamic.update_reserve")
            .await?;

        value
            .get("sid")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| BpiError::parse("sid 缺失"))
    }

    /// 查询预约详情。
    pub async fn reserve_info(
        &self,
        params: DynamicReserveInfoParams,
    ) -> BpiResult<serde_json::Value> {
        self.client
            .get(RESERVE_INFO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("dynamic.reserve_info")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn do_vote_params_reject_zero_option() {
        assert!(DynamicDoVoteParams::new(1, [0]).is_err());
        assert!(DynamicDoVoteParams::new(0, [1]).is_err());
    }

    #[test]
    fn do_vote_params_build_json_body() -> BpiResult<()> {
        let body = DynamicDoVoteParams::new(42, [1, 2])?
            .anonymity(true)
            .json_body("csrf-token");

        assert_eq!(body["vote_id"], 42);
        assert_eq!(body["votes"][1], 2);
        assert_eq!(body["anonymity"], true);
        Ok(())
    }

    #[test]
    fn remove_params_reject_non_numeric_id() {
        assert!(DynamicRemoveParams::new("abc").is_err());
    }

    #[test]
    fn reserve_params_map_action_values() -> BpiResult<()> {
        let params = DynamicReserveParams::new(7, DynamicReserveAction::Cancel)?;

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("cur_btn_status", "2".to_string()))
        );
        Ok(())
    }

    #[test]
    fn report_params_include_optional_desc() -> BpiResult<()> {
        let params = DynamicReportParams::new("999", 1)?.reason_desc("desc");

        assert!(
            params
                .form_pairs("csrf-token")
                .contains(&("reason_desc", "desc".to_string()))
        );
        Ok(())
    }

    #[test]
    fn vote_endpoints_match_documented_urls() {
        assert_eq!(
            VOTE_INFO_ENDPOINT,
            "https://api.bilibili.com/x/vote/vote_info"
        );
        assert_eq!(DO_VOTE_ENDPOINT, "https://api.bilibili.com/x/vote/do_vote");
        assert_eq!(
            OPERATE_REMOVE_ENDPOINT,
            "https://api.bilibili.com/x/dynamic/feed/operate/remove"
        );
        assert_eq!(
            DYN_RESERVE_ENDPOINT,
            "https://api.bilibili.com/x/dynamic/feed/reserve/click"
        );
        assert_eq!(
            SPACE_RESERVE_ENDPOINT,
            "https://api.bilibili.com/x/space/reserve"
        );
        assert_eq!(
            DYNAMIC_REPORT_ENDPOINT,
            "https://api.bilibili.com/x/dynamic/feed/dynamic_report/add"
        );
    }
}
