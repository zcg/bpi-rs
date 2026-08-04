//! 视频字幕内容
//!
//! 对齐 PiliPlus `VideoHttp.vttSubtitles` / `SubtitleUtils` 的字幕正文获取与
//! 格式转换（AI 字幕 / CC 字幕正文均为 JSON，`body` 数组为 `{from,to,content}`）。
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/video)

use crate::{BpiError, BpiResult};
use serde::{Deserialize, Serialize};

/// 字幕导出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtitleFormat {
    /// JSON（字幕正文原始结构）
    Json,
    /// WEBVTT 字幕文本
    Vtt,
    /// SRT 字幕文本
    Srt,
}

/// 单条字幕内容。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleLine {
    /// 起始时间（秒）
    pub from: f32,
    /// 结束时间（秒）
    pub to: f32,
    /// 显示位置（0 底部 / 2 顶部，缺失时可能不返回）
    #[serde(default)]
    pub location: Option<u8>,
    /// 字幕文本
    pub content: String,
}

/// 字幕正文文件（`subtitle_url` 指向的 JSON 内容）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleContent {
    /// 字幕行
    pub body: Vec<SubtitleLine>,
    /// 字号（0~1 比例）
    #[serde(default)]
    pub font_size: Option<f32>,
    /// 字体颜色
    #[serde(default)]
    pub font_color: Option<String>,
    /// 背景透明度（0~1）
    #[serde(default)]
    pub background_alpha: Option<f32>,
    /// 背景颜色
    #[serde(default)]
    pub background_color: Option<String>,
}

impl SubtitleContent {
    /// 渲染为 WEBVTT 文本（对齐 PiliPlus `SubtitleUtils.json2Vtt`）。
    pub fn render_vtt(&self) -> String {
        let mut out = String::from("WEBVTT\n\n");
        out.push_str(
            &self
                .body
                .iter()
                .map(|line| {
                    format!(
                        "{} --> {}\n{}",
                        vtt_timecode(line.from),
                        vtt_timecode(line.to),
                        line.content.trim()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
        out
    }

    /// 渲染为 SRT 文本（对齐 PiliPlus `SubtitleUtils.json2Srt`）。
    pub fn render_srt(&self) -> String {
        self.body
            .iter()
            .enumerate()
            .map(|(index, line)| {
                format!(
                    "{}\n{} --> {}\n{}",
                    index + 1,
                    srt_timecode(line.from),
                    srt_timecode(line.to),
                    line.content.trim()
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// 按 [`SubtitleFormat`] 渲染文本。
    pub fn render(&self, format: SubtitleFormat) -> String {
        match format {
            SubtitleFormat::Json => serde_json::to_string_pretty(self).unwrap_or_default(),
            SubtitleFormat::Vtt => self.render_vtt(),
            SubtitleFormat::Srt => self.render_srt(),
        }
    }
}

/// 下载字幕正文的参数。
///
/// B 站接口返回的 `subtitle_url` 通常是协议相对地址（`//aisubtitle.hdslb.com/...`），
/// 或已带 `http(s)://` 前缀（弹幕接口来源）。构造时统一归一化为 `https://` 绝对地址，
/// 与 PiliPlus 在 `dmView` 路径先去协议前缀再补 `https:` 的行为一致。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleParams {
    url: String,
}

impl SubtitleParams {
    /// 从字幕资源地址创建下载参数。
    pub fn new(url: impl Into<String>) -> BpiResult<Self> {
        let url = normalize_subtitle_url(&url.into())?;
        Ok(Self { url })
    }

    pub(crate) fn url(&self) -> &str {
        &self.url
    }
}

/// 归一化字幕资源地址为 `https://` 绝对 URL。
fn normalize_subtitle_url(url: &str) -> BpiResult<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err(BpiError::invalid_parameter(
            "subtitle_url",
            "subtitle url is empty",
        ));
    }

    let without_scheme = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    let normalized = if let Some(rest) = without_scheme.strip_prefix("//") {
        if rest.is_empty() || rest.starts_with('/') {
            return Err(BpiError::invalid_parameter(
                "subtitle_url",
                "subtitle url must include a host",
            ));
        }
        format!("https://{rest}")
    } else if without_scheme.starts_with('/') {
        return Err(BpiError::invalid_parameter(
            "subtitle_url",
            "subtitle url must include a host",
        ));
    } else {
        format!("https://{without_scheme}")
    };

    let parsed = reqwest::Url::parse(&normalized).map_err(|_| {
        BpiError::invalid_parameter("subtitle_url", "subtitle url is not a valid URL")
    })?;
    if parsed.scheme() != "https" {
        return Err(BpiError::invalid_parameter(
            "subtitle_url",
            "subtitle url must use https",
        ));
    }
    if parsed.host_str().unwrap_or("").is_empty() {
        return Err(BpiError::invalid_parameter(
            "subtitle_url",
            "subtitle url must include a host",
        ));
    }

    Ok(normalized)
}

/// WEBVTT 时间码（`hh:mm:ss.mmm`，对齐 PiliPlus `_vttTimecode`）。
fn vtt_timecode(seconds: f32) -> String {
    let seconds = seconds.max(0.0);
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = (seconds % 60.0).floor() as u32;
    let millis = ((seconds % 60.0 - secs as f32) * 1000.0).round() as u32;
    format!("{hours:02}:{minutes:02}:{secs:02}.{millis:03}")
}

/// SRT 时间码（`hh:mm:ss,mmm`，对齐 PiliPlus `_srtTimecode`）。
fn srt_timecode(seconds: f32) -> String {
    let seconds = seconds.max(0.0);
    let hours = (seconds / 3600.0).floor() as u32;
    let minutes = ((seconds % 3600.0) / 60.0).floor() as u32;
    let secs = (seconds % 60.0).floor() as u32;
    let millis = ((seconds % 60.0 - secs as f32) * 1000.0).round() as u32;
    format!("{hours:02}:{minutes:02}:{secs:02},{millis:03}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_subtitle_url_adds_https_to_protocol_relative_url() -> BpiResult<()> {
        let params = SubtitleParams::new("//aisubtitle.hdslb.com/bfs/subtitle/abc.json")?;

        assert_eq!(
            params.url(),
            "https://aisubtitle.hdslb.com/bfs/subtitle/abc.json"
        );
        Ok(())
    }

    #[test]
    fn normalize_subtitle_url_replaces_http_with_https() -> BpiResult<()> {
        let params = SubtitleParams::new("http://aisubtitle.hdslb.com/bfs/subtitle/abc.json")?;

        assert_eq!(
            params.url(),
            "https://aisubtitle.hdslb.com/bfs/subtitle/abc.json"
        );
        Ok(())
    }

    #[test]
    fn normalize_subtitle_url_keeps_existing_https_url() -> BpiResult<()> {
        let params = SubtitleParams::new("https://aisubtitle.hdslb.com/bfs/subtitle/abc.json")?;

        assert_eq!(
            params.url(),
            "https://aisubtitle.hdslb.com/bfs/subtitle/abc.json"
        );
        Ok(())
    }

    #[test]
    fn normalize_subtitle_url_rejects_empty_and_invalid_urls() {
        let empty = SubtitleParams::new("  ").unwrap_err();
        assert!(matches!(
            empty,
            BpiError::InvalidParameter {
                field: "subtitle_url",
                ..
            }
        ));

        let relative = SubtitleParams::new("/bfs/subtitle/abc.json").unwrap_err();
        assert!(matches!(
            relative,
            BpiError::InvalidParameter {
                field: "subtitle_url",
                ..
            }
        ));
    }

    #[test]
    fn render_vtt_formats_timecode_and_content() {
        let content = SubtitleContent {
            body: vec![
                SubtitleLine {
                    from: 6.046,
                    to: 9.046,
                    location: Some(2),
                    content: "  你好  ".to_string(),
                },
                SubtitleLine {
                    from: 10.0,
                    to: 12.5,
                    location: Some(2),
                    content: "Hello".to_string(),
                },
            ],
            font_size: None,
            font_color: None,
            background_alpha: None,
            background_color: None,
        };

        assert_eq!(
            content.render_vtt(),
            "WEBVTT\n\n00:00:06.046 --> 00:00:09.046\n你好\n\n00:00:10.000 --> 00:00:12.500\nHello"
        );
    }

    #[test]
    fn render_srt_numbers_lines() {
        let content = SubtitleContent {
            body: vec![SubtitleLine {
                from: 6.046,
                to: 9.046,
                location: Some(2),
                content: "你好".to_string(),
            }],
            font_size: None,
            font_color: None,
            background_alpha: None,
            background_color: None,
        };

        assert_eq!(
            content.render_srt(),
            "1\n00:00:06,046 --> 00:00:09,046\n你好"
        );
    }

    #[test]
    fn subtitle_json_decodes_from_bilibili_body() -> BpiResult<()> {
        let json = r##"{
            "font_size": 0.4,
            "font_color": "#FFFFFF",
            "background_alpha": 0.5,
            "background_color": "#9C27B0",
            "body": [
                { "from": 1.5, "to": 3.5, "location": 2, "content": "第一句" }
            ]
        }"##;

        let content: SubtitleContent = serde_json::from_str(json)?;
        assert_eq!(content.body.len(), 1);
        assert_eq!(content.body[0].content, "第一句");
        assert_eq!(content.font_size, Some(0.4));
        Ok(())
    }
}
