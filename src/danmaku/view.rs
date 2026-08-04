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

/// 字幕信息（字段对齐播放器接口的 `SubtitleInfo`）。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DanmakuViewSubtitle {
    pub lan: String,
    pub lan_doc: String,
    #[serde(default)]
    pub subtitles: Vec<DanmakuViewSubtitleItem>,
}

/// 单个字幕信息。
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DanmakuViewSubtitleItem {
    pub id: u64,
    pub id_str: String,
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
    /// 字幕上传者信息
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
            BpiError::InvalidParameter {
                field: "oid",
                ..
            }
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
        assert_eq!(subtitle.subtitles[0].subtitle_url_v2.as_deref(),
            Some("//aisubtitle.hdslb.com/bfs/subtitle/abc_v2.json"));
        assert_eq!(subtitle.subtitles[0].subtitle_type, 1);
        Ok(())
    }
}
