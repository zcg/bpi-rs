//! 弹幕元数据（Web JSON 版 `DmView`）
//!
//! 端点 `x/v2/dm/view` 是弹幕 gRPC `DmView` 的 Web JSON 等价物，响应中的
//! `data.subtitle` 在未登录时仍返回字幕列表（PiliPlus 在 `VideoDetailController._queryPlayInfo`
//! 中播放信息接口无字幕时即回退 `DmGrpc.dmView` 拿字幕，此处为其 Web 实现）。
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/danmaku)

use crate::{BpiError, BpiResult};
use serde::{Deserialize, Serialize};

/// `/x/v2/dm/view` 的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DanmakuViewParams {
    typ: u8,
    oid: u64,
    pid: Option<u64>,
}

impl DanmakuViewParams {
    /// 创建弹幕元数据请求参数。
    pub fn new(typ: u8, oid: u64) -> BpiResult<Self> {
        validate_danmaku_type(typ)?;
        validate_oid(oid)?;

        Ok(Self {
            typ,
            oid,
            pid: None,
        })
    }

    /// 设置可选稿件 avid（直播弹幕时的直播房间号）。
    pub fn pid(mut self, pid: u64) -> BpiResult<Self> {
        if pid == 0 {
            return Err(BpiError::invalid_parameter(
                "pid",
                "archive id must be non-zero",
            ));
        }
        self.pid = Some(pid);
        Ok(self)
    }

    pub(crate) fn query_pairs(&self) -> Vec<(String, String)> {
        let mut q = vec![
            ("type".to_string(), self.typ.to_string()),
            ("oid".to_string(), self.oid.to_string()),
        ];
        if let Some(pid) = self.pid {
            q.push(("pid".to_string(), pid.to_string()));
        }
        q
    }
}

/// `/x/v2/dm/view` 响应数据。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DanmakuViewResponseData {
    /// 弹幕分组
    pub group: Option<String>,
    pub close_btn: Option<u8>,
    pub show_btn: Option<u8>,
    /// 时间标签（`{毫秒时间戳: 标签}` 映射）
    #[serde(default)]
    pub tlist: serde_json::Value,
    /// 进度条数据
    #[serde(default)]
    pub progress: Vec<serde_json::Value>,
    /// 字幕列表（未登录时获取字幕的回退来源）
    pub subtitle: Option<DanmakuViewSubtitle>,
    /// 特殊弹幕
    #[serde(default)]
    pub special_dms: Vec<serde_json::Value>,
    /// 弹幕内容（`type=0` 无分片时内嵌）
    #[serde(default)]
    pub danmuku: Vec<serde_json::Value>,
}

/// 字幕信息（字段严格对齐 Web `x/v2/dm/view` 的真实响应）。
///
/// ⚠️ **不要把播放器接口 `x/player/wbi/v2` 的 `SubtitleInfo` 抄过来**：两者的
/// `subtitles[]` 条目字段集不同——播放器接口有 `is_lock` 而 Web `dmView` 没有；
/// Web `dmView` 有 `role`/`video_detext`/`video_mouth_shape_change`/
/// `subtitle_height` 而播放器接口没有。早期版本按"字段对齐播放器接口"实现，
/// 直接导致 dmView 回退路径 100% 解码失败。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DanmakuViewSubtitle {
    pub lan: String,
    pub lan_doc: String,
    /// 字幕列表。稿件没有任何字幕时响应是 **显式 `null`**（不是 `[]`）。
    #[serde(default, deserialize_with = "null_as_empty_vec")]
    pub subtitles: Vec<DanmakuViewSubtitleItem>,
    /// 字幕位置（Web `dmView` 返回，实测为 `null`）
    #[serde(default)]
    pub position: Option<serde_json::Value>,
    /// 字号类型（Web `dmView` 返回，实测为 `0`）
    #[serde(default)]
    pub font_size_type: u8,
}

/// 把显式 `null` 归一成空 `Vec`。
///
/// `#[serde(default)]` 只在字段**缺失**时生效；字段存在但值为 `null` 时，
/// `Vec<T>` 会报 `invalid type: null, expected a sequence`——B 站 Web `dmView`
/// 在稿件没有字幕时正是返回 `"subtitles": null`。
fn null_as_empty_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_default())
}

/// 单个字幕信息。
///
/// 字段集取证自真实 Web `dmView` 响应；离线字节样本见
/// `tests/fixtures/danmaku/dm_view_{manual_subtitles,ai_subtitle,null_subtitles}.json`。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DanmakuViewSubtitleItem {
    pub id: u64,
    pub id_str: String,
    /// 是否锁定。
    ///
    /// ⚠️ Web `dmView` 响应**从不返回**该字段（它属于播放器接口
    /// `x/player/wbi/v2`；gRPC proto `SubtitleItem` 的 11 个字段里也没有它）。
    /// 一旦定义为必填，整个字幕列表就会解码失败并报
    /// `missing field \`is_lock\``，缺省值为 `false`。要判断锁定态请走播放器接口。
    #[serde(default)]
    pub is_lock: bool,
    /// 语言类型英文字母缩写
    pub lan: String,
    /// 语言类型中文名称
    pub lan_doc: String,
    /// 资源 url 地址
    pub subtitle_url: String,
    /// 备用资源 url 地址
    #[serde(default)]
    pub subtitle_url_v2: Option<String>,
    #[serde(rename = "type")]
    pub subtitle_type: u8,
    #[serde(default)]
    pub ai_type: u8,
    #[serde(default)]
    pub ai_status: u8,
    /// 字幕角色（Web `dmView` 实测返回 `0`；对应 proto `SubtitleRole`）
    #[serde(default)]
    pub role: u8,
    /// 简版语言名（对应 proto `SubtitleItem.lan_doc_brief`，Web `dmView` 可能不返回）
    #[serde(default)]
    pub lan_doc_brief: Option<String>,
    /// 是否对视频去字（Web `dmView` 专属字段，实测 `false`）
    #[serde(default)]
    pub video_detext: bool,
    /// 是否随口型变化（Web `dmView` 专属字段，实测 `false`）
    #[serde(default)]
    pub video_mouth_shape_change: bool,
    /// 字幕高度（Web `dmView` 专属字段，实测 `null`）
    #[serde(default)]
    pub subtitle_height: Option<serde_json::Value>,
    /// 字幕上传者信息
    #[serde(default)]
    pub author: Option<serde_json::Value>,
}

fn validate_danmaku_type(typ: u8) -> BpiResult<()> {
    if typ == 0 {
        return Err(BpiError::invalid_parameter(
            "type",
            "danmaku type must be non-zero",
        ));
    }
    Ok(())
}

fn validate_oid(oid: u64) -> BpiResult<()> {
    if oid == 0 {
        return Err(BpiError::invalid_parameter(
            "oid",
            "danmaku oid must be non-zero",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn danmaku_view_params_serializes_query() -> Result<(), BpiError> {
        let params = DanmakuViewParams::new(1, 62131)?.pid(170001)?;

        assert_eq!(
            params.query_pairs(),
            vec![
                ("type".to_string(), "1".to_string()),
                ("oid".to_string(), "62131".to_string()),
                ("pid".to_string(), "170001".to_string())
            ]
        );
        Ok(())
    }

    #[test]
    fn danmaku_view_params_rejects_zero_oid() {
        let err = DanmakuViewParams::new(1, 0).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "oid", .. }
        ));
    }

    #[test]
    fn danmaku_view_response_decodes_subtitle() -> BpiResult<()> {
        let json = r#"{
            "code": 0,
            "message": "0",
            "data": {
                "group": "E1",
                "subtitle": {
                    "lan": "zh-Hans",
                    "lan_doc": "中文（简体）",
                    "subtitles": [
                        {
                            "id": 543210,
                            "id_str": "543210",
                            "is_lock": false,
                            "lan": "ai-zh",
                            "lan_doc": "中文（简体）",
                            "subtitle_url": "//aisubtitle.hdslb.com/bfs/subtitle/abc.json",
                            "subtitle_url_v2": "//aisubtitle.hdslb.com/bfs/subtitle/abc_v2.json",
                            "type": 1,
                            "ai_type": 0,
                            "ai_status": 2
                        }
                    ]
                }
            }
        }"#;

        let data =
            crate::response::ApiEnvelope::<DanmakuViewResponseData>::from_slice(json.as_bytes())?
                .into_payload()?;

        let subtitle = data.subtitle.expect("subtitle should be present");
        assert_eq!(subtitle.lan, "zh-Hans");
        assert_eq!(subtitle.subtitles.len(), 1);
        assert_eq!(
            subtitle.subtitles[0].subtitle_url_v2.as_deref(),
            Some("//aisubtitle.hdslb.com/bfs/subtitle/abc_v2.json")
        );
        assert_eq!(subtitle.subtitles[0].subtitle_type, 1);
        Ok(())
    }

    // ---- 真实响应样本回归（离线固定字节，不依赖联网）----
    //
    // Web JSON 版 `x/v2/dm/view` 的 `subtitle.subtitles[]` **不含** `is_lock`
    // （该字段只存在于 gRPC proto / 移动端 JSON），实际含 `role`、
    // `video_detext`、`video_mouth_shape_change`、`subtitle_height`。

    /// 12 条人工字幕：`?type=1&oid=137649199`（BV1GJ411x7h7，未登录）。
    const REAL_MANUAL_SUBTITLES: &[u8] =
        include_bytes!("../../tests/fixtures/danmaku/dm_view_manual_subtitles.json");

    /// 1 条 AI 字幕（`lan=ai-zh`、`type=1`、`ai_status=2`）。
    const REAL_AI_SUBTITLE: &[u8] =
        include_bytes!("../../tests/fixtures/danmaku/dm_view_ai_subtitle.json");

    /// `subtitle.subtitles` 显式为 `null`（该稿件没有任何字幕）。
    const REAL_NULL_SUBTITLES: &[u8] =
        include_bytes!("../../tests/fixtures/danmaku/dm_view_null_subtitles.json");

    fn decode_real(bytes: &[u8]) -> DanmakuViewResponseData {
        crate::response::ApiEnvelope::<DanmakuViewResponseData>::from_slice(bytes)
            .expect("envelope should decode")
            .into_payload()
            .expect("payload should decode")
    }

    #[test]
    fn dm_view_decodes_real_manual_subtitle_fixture() {
        let data = decode_real(REAL_MANUAL_SUBTITLES);
        let subtitle = data.subtitle.expect("subtitle should be present");

        assert_eq!(subtitle.subtitles.len(), 12);
        assert!(subtitle.subtitles.iter().all(|s| s.subtitle_type == 0));
        assert_eq!(subtitle.subtitles[0].lan, "zh-CN");
        assert_eq!(subtitle.subtitles[0].id, 42_553_898_841_407_491);
        assert_eq!(subtitle.subtitles[11].lan, "ase");
    }

    #[test]
    fn dm_view_decodes_real_ai_subtitle_fixture() {
        let data = decode_real(REAL_AI_SUBTITLE);
        let subtitle = data.subtitle.expect("subtitle should be present");

        assert_eq!(subtitle.subtitles.len(), 1);
        let item = &subtitle.subtitles[0];
        assert_eq!(item.lan, "ai-zh");
        assert_eq!(item.subtitle_type, 1, "type=1 即 AI 字幕");
        assert_eq!(item.ai_status, 2);
    }

    #[test]
    fn dm_view_decodes_null_subtitles_as_empty() {
        let data = decode_real(REAL_NULL_SUBTITLES);
        let subtitle = data.subtitle.expect("subtitle should be present");

        assert!(subtitle.subtitles.is_empty(), "null 应视为空列表");
    }

    /// 联网回归：确认 B 站真实响应结构没有再次漂移。
    ///
    /// 离线 fixture 只证明"给定这份字节能解"，这条证明"**今天**的线上响应
    /// 仍然能被解"——即 fixture 没有过期。手动跑：
    /// `BPI_LIVE_TEST=1 cargo test --lib dm_view_live -- --ignored`
    #[ignore = "legacy live API test; requires explicit BPI_LIVE_TEST review"]
    #[tokio::test]
    async fn dm_view_live_response_decodes() -> BpiResult<()> {
        if std::env::var("BPI_LIVE_TEST").ok().as_deref() != Some("1") {
            return Ok(());
        }

        let client = crate::BpiClient::new()?;
        // BV1GJ411x7h7 / cid=137649199：未登录时播放信息接口 0 条字幕，
        // 而 dmView 有 12 条人工字幕——正是回退路径要救的那个场景。
        let view = client
            .danmaku()
            .dm_view(DanmakuViewParams::new(1, 137_649_199)?)
            .await?;
        let tracks = view.subtitle.map(|s| s.subtitles).unwrap_or_default();

        assert_eq!(tracks.len(), 12, "线上响应应解出 12 条人工字幕");
        assert!(tracks.iter().all(|t| t.subtitle_type == 0));

        Ok(())
    }
}
