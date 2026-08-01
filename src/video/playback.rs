//! 视频快照、高能进度条、播放上报与稿件投诉接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/video)

use serde::{Deserialize, Serialize};

use crate::ids::{Aid, Cid, Mid};
use crate::sign::app::AppSigner;
use crate::video::VideoClient;
use crate::video::params::{VideoId, video_id_query_pairs};
use crate::{BilibiliRequest, BpiError, BpiResult};

const VIDEOSHOT_ENDPOINT: &str = "https://api.bilibili.com/x/player/videoshot";
const PVIDEO_ENDPOINT: &str = "https://api.bilibili.com/pvideo";
const PBP_DATA_ENDPOINT: &str = "https://bvc.bilivideo.com/pbp/data";
const HEARTBEAT_ENDPOINT: &str = "https://api.bilibili.com/x/click-interface/web/heartbeat";
const CLICK_WEB_H5_ENDPOINT: &str = "https://api.bilibili.com/x/click-interface/click/web/h5";
const APPEAL_TAGS_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/archive/appeal/tags";
const APPEAL_SUBMIT_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/appeal/v2/submit";
const TV_PLAY_URL_ENDPOINT: &str = "https://api.bilibili.com/x/tv/playurl";

/// 视频快照（进度条预览雪碧图）信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoShot {
    /// bin 格式截取时间表 URL。
    #[serde(default)]
    pub pvdata: String,
    /// 每行图片数。
    #[serde(default)]
    pub img_x_len: u32,
    /// 每列图片数。
    #[serde(default)]
    pub img_y_len: u32,
    /// 每张子图宽度。
    #[serde(default)]
    pub img_x_size: u32,
    /// 每张子图高度。
    #[serde(default)]
    pub img_y_size: u32,
    /// 雪碧图 URL 列表。
    #[serde(default)]
    pub image: Vec<String>,
    /// JSON 数组格式的截取时间表，仅在请求 `index=1` 时返回。
    #[serde(default)]
    pub index: Vec<i64>,
}

/// 高能进度条采样数据。
///
/// 该 endpoint 直接返回裸 JSON，不带 Bilibili 的标准 envelope。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoProgressBarData {
    /// 采样间隔秒数。
    #[serde(default)]
    pub step_sec: u32,
    /// 采样标签串。
    #[serde(default)]
    pub tagstr: String,
    /// 采样顶点值。
    #[serde(default)]
    pub events: VideoProgressBarEvents,
    /// 调试信息。
    #[serde(default)]
    pub debug: Option<String>,
}

/// 高能进度条的顶点序列。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VideoProgressBarEvents {
    /// 默认顶点值列表。
    #[serde(default, rename = "default")]
    pub default_events: Vec<f64>,
}

/// 稿件投诉类型。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoAppealTag {
    /// 投诉理由 tid。
    pub tid: u64,
    /// 类型名称。
    #[serde(default)]
    pub name: String,
    /// 类型备注。
    #[serde(default)]
    pub remark: String,
    /// 排序权重。
    #[serde(default)]
    pub weight: i64,
    /// 该类型附带的表单控件。
    #[serde(default)]
    pub controls: Vec<VideoAppealControl>,
}

/// 稿件投诉类型附带的表单控件描述。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoAppealControl {
    /// 控件所属 tid。
    #[serde(default)]
    pub tid: u64,
    /// 控件字段名。
    #[serde(default)]
    pub name: String,
    /// 控件标题。
    #[serde(default)]
    pub title: String,
    /// 控件类型。
    #[serde(default)]
    pub component: String,
    /// 输入占位提示。
    #[serde(default)]
    pub placeholder: String,
    /// 是否必填。
    #[serde(default)]
    pub required: i32,
}

/// `/x/player/videoshot` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoShotParams {
    id: VideoId,
    cid: Option<Cid>,
    with_index: bool,
}

impl VideoShotParams {
    /// 使用已验证的视频 ID 创建快照参数。
    pub fn new(id: VideoId) -> Self {
        Self {
            id,
            cid: None,
            with_index: false,
        }
    }

    /// 指定分 P。
    pub fn cid(mut self, cid: Cid) -> Self {
        self.cid = Some(cid);
        self
    }

    /// 请求 JSON 数组格式的截取时间表。
    pub fn with_index(mut self, with_index: bool) -> Self {
        self.with_index = with_index;
        self
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = video_id_query_pairs(&self.id);
        if let Some(cid) = self.cid {
            pairs.push(("cid", cid.to_string()));
        }
        if self.with_index {
            pairs.push(("index", "1".to_string()));
        }
        pairs
    }
}

/// `/pvideo` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoCoverPreviewParams {
    aid: Aid,
}

impl VideoCoverPreviewParams {
    /// 使用已验证的 AV 号创建参数。
    pub fn new(aid: Aid) -> Self {
        Self { aid }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        vec![("aid", self.aid.to_string())]
    }
}

/// `/pbp/data` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoProgressBarParams {
    id: VideoId,
    cid: Cid,
}

impl VideoProgressBarParams {
    /// 使用已验证的视频 ID 与分 P ID 创建参数。
    pub fn new(id: VideoId, cid: Cid) -> Self {
        Self { id, cid }
    }

    pub(crate) fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("cid", self.cid.to_string())];
        pairs.extend(video_id_query_pairs(&self.id));
        pairs
    }
}

/// `/x/click-interface/web/heartbeat` 的参数。
///
/// Bilibili 会把部分字段同时放进查询串并做 WBI 签名，
/// 因此该结构同时负责构造表单和待签名的 `w_` 前缀参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoHeartbeatParams {
    id: VideoId,
    cid: Cid,
    mid: Option<Mid>,
    played_time: u64,
    realtime: Option<u64>,
    real_played_time: Option<u64>,
    video_duration: Option<u64>,
    last_play_progress_time: Option<u64>,
    start_ts: Option<u64>,
    play_type: Option<u8>,
    dt: u8,
    spmid: String,
}

impl VideoHeartbeatParams {
    /// 创建一次播放心跳上报参数。
    ///
    /// `played_time` 是当前播放进度，单位为秒。
    pub fn new(id: VideoId, cid: Cid, played_time: u64) -> Self {
        Self {
            id,
            cid,
            mid: None,
            played_time,
            realtime: None,
            real_played_time: None,
            video_duration: None,
            last_play_progress_time: None,
            start_ts: None,
            play_type: None,
            dt: 2,
            spmid: "333.788.0.0".to_string(),
        }
    }

    /// 设置上报账号 mid。
    pub fn mid(mut self, mid: Mid) -> Self {
        self.mid = Some(mid);
        self
    }

    /// 设置本轮会话真实播放时长，单位为秒。
    pub fn realtime(mut self, realtime: u64) -> Self {
        self.realtime = Some(realtime);
        self
    }

    /// 设置本轮会话真实视频播放持续时长，单位为秒。
    pub fn real_played_time(mut self, real_played_time: u64) -> Self {
        self.real_played_time = Some(real_played_time);
        self
    }

    /// 设置视频总时长，单位为秒。
    pub fn video_duration(mut self, video_duration: u64) -> Self {
        self.video_duration = Some(video_duration);
        self
    }

    /// 设置累计播放进度，单位为秒。
    pub fn last_play_progress_time(mut self, last_play_progress_time: u64) -> Self {
        self.last_play_progress_time = Some(last_play_progress_time);
        self
    }

    /// 设置本轮播放开始时刻的 UNIX 秒级时间戳。
    pub fn start_ts(mut self, start_ts: u64) -> Self {
        self.start_ts = Some(start_ts);
        self
    }

    /// 设置播放动作类型。
    pub fn play_type(mut self, play_type: u8) -> Self {
        self.play_type = Some(play_type);
        self
    }

    /// 覆盖 `spmid` 上报位置标识。
    pub fn spmid(mut self, spmid: impl Into<String>) -> Self {
        self.spmid = spmid.into();
        self
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = video_id_query_pairs(&self.id);
        pairs.push(("cid", self.cid.to_string()));
        pairs.push(("played_time", self.played_time.to_string()));
        pairs.push(("dt", self.dt.to_string()));
        pairs.push(("outer", "0".to_string()));
        pairs.push(("spmid", self.spmid.clone()));

        if let Some(mid) = self.mid {
            pairs.push(("mid", mid.to_string()));
        }
        if let Some(realtime) = self.realtime {
            pairs.push(("realtime", realtime.to_string()));
        }
        if let Some(real_played_time) = self.real_played_time {
            pairs.push(("real_played_time", real_played_time.to_string()));
        }
        if let Some(video_duration) = self.video_duration {
            pairs.push(("video_duration", video_duration.to_string()));
        }
        if let Some(last_play_progress_time) = self.last_play_progress_time {
            pairs.push((
                "last_play_progress_time",
                last_play_progress_time.to_string(),
            ));
        }
        if let Some(start_ts) = self.start_ts {
            pairs.push(("start_ts", start_ts.to_string()));
        }
        if let Some(play_type) = self.play_type {
            pairs.push(("play_type", play_type.to_string()));
        }

        pairs.push(("csrf", csrf.to_string()));
        pairs
    }

    /// 构造需要参与 WBI 签名的 `w_` 前缀查询参数。
    pub(crate) fn signed_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = Vec::new();

        if let Some(start_ts) = self.start_ts {
            pairs.push(("w_start_ts", start_ts.to_string()));
        }
        if let Some(mid) = self.mid {
            pairs.push(("w_mid", mid.to_string()));
        }
        if let VideoId::Aid(aid) = &self.id {
            pairs.push(("w_aid", aid.to_string()));
        }
        pairs.push(("w_dt", self.dt.to_string()));
        if let Some(realtime) = self.realtime {
            pairs.push(("w_realtime", realtime.to_string()));
        }
        pairs.push(("w_playedtime", self.played_time.to_string()));
        if let Some(real_played_time) = self.real_played_time {
            pairs.push(("w_real_played_time", real_played_time.to_string()));
        }
        if let Some(video_duration) = self.video_duration {
            pairs.push(("w_video_duration", video_duration.to_string()));
        }
        if let Some(last_play_progress_time) = self.last_play_progress_time {
            pairs.push((
                "w_last_play_progress_time",
                last_play_progress_time.to_string(),
            ));
        }
        pairs.push(("web_location", "1315873".to_string()));

        pairs
    }
}

/// `/x/click-interface/click/web/h5` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoClickParams {
    aid: Aid,
    cid: Option<Cid>,
    mid: Option<Mid>,
    part: Option<u32>,
    stime: Option<u64>,
    ftime: Option<u64>,
    spmid: String,
}

impl VideoClickParams {
    /// 创建一次开始播放上报参数。
    pub fn new(aid: Aid) -> Self {
        Self {
            aid,
            cid: None,
            mid: None,
            part: None,
            stime: None,
            ftime: None,
            spmid: "333.788.0.0".to_string(),
        }
    }

    /// 指定分 P cid。
    pub fn cid(mut self, cid: Cid) -> Self {
        self.cid = Some(cid);
        self
    }

    /// 设置上报账号 mid。
    pub fn mid(mut self, mid: Mid) -> Self {
        self.mid = Some(mid);
        self
    }

    /// 指定分 P 序号。
    pub fn part(mut self, part: u32) -> Self {
        self.part = Some(part);
        self
    }

    /// 设置开始播放时刻与点击时刻的 UNIX 秒级时间戳。
    pub fn timestamps(mut self, stime: u64, ftime: u64) -> Self {
        self.stime = Some(stime);
        self.ftime = Some(ftime);
        self
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("aid", self.aid.to_string())];

        if let Some(cid) = self.cid {
            pairs.push(("cid", cid.to_string()));
        }
        if let Some(mid) = self.mid {
            pairs.push(("mid", mid.to_string()));
        }
        if let Some(part) = self.part {
            pairs.push(("part", part.to_string()));
        }
        if let Some(stime) = self.stime {
            pairs.push(("stime", stime.to_string()));
        }
        if let Some(ftime) = self.ftime {
            pairs.push(("ftime", ftime.to_string()));
        }

        pairs.push(("outer", "0".to_string()));
        pairs.push(("spmid", self.spmid.clone()));
        pairs.push(("csrf", csrf.to_string()));
        pairs
    }

    /// 构造需要参与 WBI 签名的 `w_` 前缀查询参数。
    pub(crate) fn signed_query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("w_aid", self.aid.to_string())];

        if let Some(part) = self.part {
            pairs.push(("w_part", part.to_string()));
        }
        if let Some(ftime) = self.ftime {
            pairs.push(("w_ftime", ftime.to_string()));
        }
        if let Some(stime) = self.stime {
            pairs.push(("w_stime", stime.to_string()));
        }
        pairs.push(("web_location", "1315873".to_string()));

        pairs
    }
}

/// TV 投屏取流的目标类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TvPlayUrlKind {
    /// UGC 视频，`object_id` 为 avid。
    Ugc,
    /// PGC 剧集，`object_id` 为 epid。
    Pgc,
}

impl TvPlayUrlKind {
    fn as_query_value(self) -> &'static str {
        match self {
            Self::Ugc => "1",
            Self::Pgc => "2",
        }
    }
}

/// `/x/tv/playurl` 的参数。
///
/// 该接口需要 APP 签名（`appkey`/`ts`/`sign` 由调用方生成），
/// `access_key` 可选（未登录时不传）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TvPlayUrlParams {
    cid: u64,
    object_id: u64,
    kind: TvPlayUrlKind,
    qn: u32,
    appkey: String,
    ts: u64,
    sign: String,
    access_key: Option<String>,
}

impl TvPlayUrlParams {
    /// 创建 TV 投屏取流参数。
    ///
    /// # Errors
    ///
    /// cid 或 object_id 为 0、签名不完整时返回 [`BpiError::InvalidParameter`]。
    pub fn new(
        cid: u64,
        object_id: u64,
        kind: TvPlayUrlKind,
        appkey: impl Into<String>,
        ts: u64,
        sign: impl Into<String>,
    ) -> BpiResult<Self> {
        if cid == 0 {
            return Err(BpiError::invalid_parameter("cid", "id must be non-zero"));
        }
        if object_id == 0 {
            return Err(BpiError::invalid_parameter(
                "object_id",
                "id must be non-zero",
            ));
        }
        let appkey = appkey.into();
        let sign = sign.into();
        if appkey.trim().is_empty() || sign.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "app_sign",
                "appkey and sign must not be empty",
            ));
        }

        Ok(Self {
            cid,
            object_id,
            kind,
            qn: 80,
            appkey,
            ts,
            sign,
            access_key: None,
        })
    }

    /// 使用 [`AppSigner`] 与当前参数集自动生成 APP 签名。
    ///
    /// 应作为 builder 的最后一步调用：`sign` 基于当前完整参数集计算，
    /// 之后再修改字段（如调用 [`Self::qn`] 或 [`Self::access_key`]）
    /// 不会反映到签名上。
    pub fn sign_with(mut self, signer: &AppSigner, ts: u64) -> BpiResult<Self> {
        let base = self
            .query_pairs()
            .into_iter()
            .filter(|(key, _)| *key != "sign")
            .collect::<Vec<_>>();
        let sign = signer.sign_at(base, ts)?;
        self.appkey = signer.appkey().to_string();
        self.ts = ts;
        self.sign = sign;
        Ok(self)
    }

    /// 使用 [`AppSigner`] 创建参数并自动生成 APP 签名。
    ///
    /// 等价于 [`Self::new`] 传入占位签名后调用 [`Self::sign_with`]。
    /// 如需附加 access_key 或调整清晰度，请在调用本方法之前使用
    /// [`Self::access_key`] / [`Self::qn`]，使这些参数参与签名。
    pub fn new_signed(
        cid: u64,
        object_id: u64,
        kind: TvPlayUrlKind,
        signer: &AppSigner,
        ts: u64,
    ) -> BpiResult<Self> {
        let params = Self::new(cid, object_id, kind, signer.appkey(), ts, "0")?;
        params.sign_with(signer, ts)
    }

    /// 设置清晰度编码。
    pub fn qn(mut self, qn: u32) -> Self {
        self.qn = qn;
        self
    }

    /// 附加 APP 登录 access_key。
    pub fn access_key(mut self, access_key: impl Into<String>) -> Self {
        self.access_key = Some(access_key.into());
        self
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("actionKey", "appkey".to_string()),
            ("cid", self.cid.to_string()),
            ("object_id", self.object_id.to_string()),
            ("playurl_type", self.kind.as_query_value().to_string()),
            ("fourk", "1".to_string()),
            ("is_proj", "1".to_string()),
            ("mobi_app", "android".to_string()),
            ("platform", "android".to_string()),
            ("protocol", "0".to_string()),
            ("qn", self.qn.to_string()),
            ("appkey", self.appkey.clone()),
            ("ts", self.ts.to_string()),
            ("sign", self.sign.clone()),
        ];
        if let Some(access_key) = &self.access_key {
            pairs.push(("access_key", access_key.clone()));
            pairs.push(("mobile_access_key", access_key.clone()));
        }
        pairs
    }
}

/// `/x/web-interface/appeal/v2/submit` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoAppealParams {
    aid: Aid,
    tid: u64,
    desc: String,
    attach: Vec<String>,
}

impl VideoAppealParams {
    /// 创建稿件投诉参数。
    ///
    /// # Errors
    ///
    /// `tid` 为 0 或 `desc` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(aid: Aid, tid: u64, desc: impl Into<String>) -> BpiResult<Self> {
        if tid == 0 {
            return Err(BpiError::invalid_parameter("tid", "id must be non-zero"));
        }

        let desc = desc.into();
        if desc.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "desc",
                "appeal description must not be empty",
            ));
        }

        Ok(Self {
            aid,
            tid,
            desc,
            attach: Vec::new(),
        })
    }

    /// 附加投诉材料 URL 列表。
    pub fn attach(mut self, attach: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.attach = attach.into_iter().map(Into::into).collect();
        self
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("aid", self.aid.to_string()),
            ("tid", self.tid.to_string()),
            ("desc", self.desc.clone()),
        ];

        if !self.attach.is_empty() {
            pairs.push(("attach", self.attach.join(",")));
        }

        pairs.push(("csrf", csrf.to_string()));
        pairs
    }
}

impl<'a> VideoClient<'a> {
    /// 获取视频进度条预览雪碧图信息。
    pub async fn videoshot(&self, params: VideoShotParams) -> BpiResult<VideoShot> {
        self.client
            .get(VIDEOSHOT_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.videoshot")
            .await
    }

    /// 获取用于封面预览的视频快照信息。
    pub async fn cover_preview(&self, params: VideoCoverPreviewParams) -> BpiResult<VideoShot> {
        self.client
            .get(PVIDEO_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.cover_preview")
            .await
    }

    /// 获取高能进度条的弹幕趋势采样数据。
    ///
    /// 该 endpoint 返回裸 JSON，因此不走标准 envelope 解码路径。
    pub async fn progress_bar(
        &self,
        params: VideoProgressBarParams,
    ) -> BpiResult<VideoProgressBarData> {
        let bytes = self
            .client
            .get(PBP_DATA_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_request("video.progress_bar")
            .await?;

        serde_json::from_slice(&bytes).map_err(BpiError::from)
    }

    /// 上报一次视频播放心跳。
    pub async fn report_heartbeat(&self, params: VideoHeartbeatParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_query = self
            .client
            .sign_wbi_params(params.signed_query_pairs())
            .await?;

        self.client
            .post(HEARTBEAT_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_query)
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("video.report_heartbeat")
            .await
            .map(|_| ())
    }

    /// 上报一次开始观看视频事件。
    pub async fn report_click(&self, params: VideoClickParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;
        let signed_query = self
            .client
            .sign_wbi_params(params.signed_query_pairs())
            .await?;

        self.client
            .post(CLICK_WEB_H5_ENDPOINT)
            .with_bilibili_headers()
            .query(&signed_query)
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("video.report_click")
            .await
            .map(|_| ())
    }

    /// 获取稿件投诉的可选类型。
    pub async fn appeal_tags(&self) -> BpiResult<Vec<VideoAppealTag>> {
        self.client
            .get(APPEAL_TAGS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("video.appeal_tags")
            .await
    }

    /// 获取 TV 投屏播放地址。
    pub async fn tv_play_url(&self, params: TvPlayUrlParams) -> BpiResult<serde_json::Value> {
        self.client
            .get(TV_PLAY_URL_ENDPOINT)
            .with_bilibili_headers()
            .query(&params.query_pairs())
            .send_bpi_payload("video.tv_play_url")
            .await
    }

    /// 提交稿件投诉。
    pub async fn appeal_submit(&self, params: VideoAppealParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(APPEAL_SUBMIT_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("video.appeal_submit")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;
    use crate::ids::Bvid;

    const TEST_AID: u64 = 12_345;
    const TEST_CID: u64 = 67_890;
    const TEST_BVID: &str = "BV1xx411c7mD";

    fn aid() -> BpiResult<Aid> {
        Aid::new(TEST_AID)
    }

    fn cid() -> BpiResult<Cid> {
        Cid::new(TEST_CID)
    }

    fn bvid_id() -> BpiResult<VideoId> {
        Ok(VideoId::Bvid(TEST_BVID.parse::<Bvid>()?))
    }

    #[test]
    fn videoshot_params_omit_optional_fields_by_default() -> BpiResult<()> {
        let params = VideoShotParams::new(bvid_id()?);

        assert_eq!(params.query_pairs(), vec![("bvid", TEST_BVID.to_string())]);
        Ok(())
    }

    #[test]
    fn videoshot_params_include_cid_and_index() -> BpiResult<()> {
        let params = VideoShotParams::new(bvid_id()?)
            .cid(cid()?)
            .with_index(true);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("bvid", TEST_BVID.to_string()),
                ("cid", TEST_CID.to_string()),
                ("index", "1".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn progress_bar_params_put_cid_first() -> BpiResult<()> {
        let params = VideoProgressBarParams::new(bvid_id()?, cid()?);

        assert_eq!(
            params.query_pairs(),
            vec![
                ("cid", TEST_CID.to_string()),
                ("bvid", TEST_BVID.to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn heartbeat_params_carry_required_form_fields() -> BpiResult<()> {
        let params = VideoHeartbeatParams::new(bvid_id()?, cid()?, 42);
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("played_time", "42".to_string())));
        assert!(form.contains(&("cid", TEST_CID.to_string())));
        assert!(form.contains(&("csrf", "csrf-token".to_string())));
        Ok(())
    }

    #[test]
    fn heartbeat_signed_query_uses_w_prefix() -> BpiResult<()> {
        let params = VideoHeartbeatParams::new(bvid_id()?, cid()?, 42).realtime(30);
        let signed = params.signed_query_pairs();

        assert!(signed.contains(&("w_playedtime", "42".to_string())));
        assert!(signed.contains(&("w_realtime", "30".to_string())));
        assert!(signed.contains(&("web_location", "1315873".to_string())));
        Ok(())
    }

    #[test]
    fn click_params_include_timestamps_when_set() -> BpiResult<()> {
        let params = VideoClickParams::new(aid()?).part(1).timestamps(100, 200);
        let form = params.form_pairs("csrf-token");

        assert!(form.contains(&("stime", "100".to_string())));
        assert!(form.contains(&("ftime", "200".to_string())));
        assert!(
            params
                .signed_query_pairs()
                .contains(&("w_part", "1".to_string()))
        );
        Ok(())
    }

    #[test]
    fn appeal_params_reject_zero_tid() -> BpiResult<()> {
        let err = VideoAppealParams::new(aid()?, 0, "reason").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "tid", .. }
        ));
        Ok(())
    }

    #[test]
    fn appeal_params_reject_blank_description() -> BpiResult<()> {
        let err = VideoAppealParams::new(aid()?, 1, "   ").unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "desc", .. }
        ));
        Ok(())
    }

    #[test]
    fn appeal_params_join_attachments() -> BpiResult<()> {
        let params = VideoAppealParams::new(aid()?, 3, "reason")?.attach([
            "https://example.invalid/a.png",
            "https://example.invalid/b.png",
        ]);

        assert!(params.form_pairs("csrf-token").contains(&(
            "attach",
            "https://example.invalid/a.png,https://example.invalid/b.png".to_string()
        )));
        Ok(())
    }

    #[test]
    fn videoshot_envelope_decodes_sprite_metadata() -> BpiResult<()> {
        let payload = ApiEnvelope::<VideoShot>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"pvdata":"//example.invalid/a.bin","img_x_len":10,"img_y_len":10,"img_x_size":160,"img_y_size":90,"image":["//example.invalid/1.jpg"],"index":[0,2,4]}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.img_x_len, 10);
        assert_eq!(payload.image.len(), 1);
        assert_eq!(payload.index, vec![0, 2, 4]);
        Ok(())
    }

    #[test]
    fn progress_bar_decodes_bare_json_without_envelope() -> BpiResult<()> {
        let data: VideoProgressBarData = serde_json::from_slice(
            br#"{"step_sec":9,"tagstr":"","events":{"default":[0.1,0.9]},"debug":""}"#,
        )?;

        assert_eq!(data.step_sec, 9);
        assert_eq!(data.events.default_events, vec![0.1, 0.9]);
        Ok(())
    }

    #[test]
    fn appeal_tags_envelope_decodes_list() -> BpiResult<()> {
        let payload = ApiEnvelope::<Vec<VideoAppealTag>>::from_slice(
            r#"{"code":0,"message":"0","ttl":1,"data":[{"tid":1,"name":"内容违规","remark":"","weight":10,"controls":[{"tid":1,"name":"desc","title":"描述","component":"textarea","placeholder":"请填写","required":1}]}]}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.len(), 1);
        assert_eq!(payload[0].name, "内容违规");
        assert_eq!(payload[0].controls.len(), 1);
        Ok(())
    }

    #[test]
    fn playback_endpoints_match_documented_urls() {
        assert_eq!(
            VIDEOSHOT_ENDPOINT,
            "https://api.bilibili.com/x/player/videoshot"
        );
        assert_eq!(PVIDEO_ENDPOINT, "https://api.bilibili.com/pvideo");
        assert_eq!(PBP_DATA_ENDPOINT, "https://bvc.bilivideo.com/pbp/data");
        assert_eq!(
            HEARTBEAT_ENDPOINT,
            "https://api.bilibili.com/x/click-interface/web/heartbeat"
        );
        assert_eq!(
            CLICK_WEB_H5_ENDPOINT,
            "https://api.bilibili.com/x/click-interface/click/web/h5"
        );
        assert_eq!(
            APPEAL_TAGS_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/archive/appeal/tags"
        );
        assert_eq!(
            APPEAL_SUBMIT_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/appeal/v2/submit"
        );
    }

    #[test]
    fn tv_play_url_new_signed_covers_sent_query() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        let params = TvPlayUrlParams::new_signed(1_000, 1_500, TvPlayUrlKind::Ugc, &signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.appkey, signer.appkey());
        assert_eq!(params.ts, ts);
        assert_eq!(params.sign, expected);
        Ok(())
    }

    #[test]
    fn tv_play_url_signed_with_access_key_covers_optional_pair() -> BpiResult<()> {
        let signer = AppSigner::android();
        let ts = 1_700_000_000;
        // access_key 参与签名：先附加再统一 sign_with。
        let params = TvPlayUrlParams::new_signed(1_000, 1_500, TvPlayUrlKind::Ugc, &signer, ts)?
            .access_key("ak")
            .sign_with(&signer, ts)?;
        let expected = signer.sign_at(
            params
                .query_pairs()
                .into_iter()
                .filter(|(key, _)| *key != "sign")
                .collect::<Vec<_>>(),
            ts,
        )?;

        assert_eq!(params.sign, expected);
        assert!(
            params
                .query_pairs()
                .contains(&("access_key", "ak".to_string()))
        );
        Ok(())
    }
}
