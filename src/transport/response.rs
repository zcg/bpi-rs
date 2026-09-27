use std::time::Duration;

use bytes::Bytes;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::{BpiError, BpiResult, response::ApiEnvelope};

/// 可安全写入响应日志的元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseMetadata {
    pub status: u16,
    pub duration: Duration,
    pub api_code: Option<i32>,
}

/// 原始 HTTP 响应字节和安全响应元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportResponse {
    pub metadata: ResponseMetadata,
    pub body: Bytes,
}

/// 已解码的 JSON API envelope，以及解析前观察到的响应元数据。
#[derive(Debug, Clone)]
pub struct TransportEnvelope<T> {
    pub metadata: ResponseMetadata,
    pub envelope: ApiEnvelope<T>,
}

/// 响应头 + 风控凭证的一次性探测。
///
/// 单独建模（而不是复用 `ApiEnvelope<IgnoredAny>`）是为了在**同一遍扫描**里既取到
/// `code`/`message`，又不漏掉 `data.v_voucher`。
///
/// 关键性质：`data` 的类型是 [`VoucherProbe`] 而非 `IgnoredAny`——serde 命中已知
/// 字段就取值、遇未知字段跳过，**不构造 `serde_json::Value` 树**。这是本结构存在
/// 的全部理由：凭证检测做成全接口默认行为后，若沿用"再 `from_slice::<Value>` 解析
/// 一次完整响应"的做法，等于每个响应多一次全量 JSON 解析 + 全量分配，而这笔开销
/// 会落在 `playurl`（数百 KB）、首页推荐流、弹幕列表这些热路径上。
#[derive(Debug, Deserialize)]
struct HeaderProbe<'a> {
    #[serde(default)]
    code: Option<i32>,
    #[serde(default)]
    errno: Option<i32>,
    #[serde(default, borrow)]
    data: Option<VoucherProbe<'a>>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    msg: Option<String>,
    #[serde(default, rename = "showMsg")]
    show_msg: Option<String>,
    #[serde(default)]
    status: bool,
}

/// 只关心风控凭证、其余字段全部跳过的 `data` 探测。
#[derive(Debug, Deserialize)]
struct VoucherProbe<'a> {
    #[serde(default, borrow)]
    v_voucher: Option<&'a str>,
}

/// 本进程累计检测到 `data.v_voucher` 风控凭证的次数。
///
/// 存在的理由：风控的伪装形态是 `code=0` + 结构完整但业务字段被清空的 `data`。
/// 假如不检测，宿主拿到的就是一份"看起来完全正常"的空数据，排查时**看不出任何
/// 异常**——这比报错难查得多。把命中次数做成可查询状态，宿主才能在出问题时第一
/// 时间确认"这是风控，不是接口变更"。
static V_VOUCHER_HITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 本进程累计检测到的 `v_voucher` 风控次数。
pub fn risk_control_voucher_hits() -> u64 {
    V_VOUCHER_HITS.load(std::sync::atomic::Ordering::Relaxed)
}

impl<'a> HeaderProbe<'a> {
    fn code(&self) -> i32 {
        self.code.or(self.errno).unwrap_or_default()
    }

    fn message(&self) -> String {
        self.message
            .clone()
            .or_else(|| self.msg.clone())
            .or_else(|| self.show_msg.clone())
            .unwrap_or_default()
    }

    /// 非空的风控凭证（空串不算——成功响应里常见 `v_voucher: ""` 的占位）。
    fn voucher(&self) -> Option<String> {
        self.data
            .as_ref()
            .and_then(|data| data.v_voucher)
            .filter(|voucher| !voucher.is_empty())
            .map(str::to_string)
    }
}

impl TransportResponse {
    /// 将此响应解码为 Bilibili JSON API envelope。
    pub fn decode_api_envelope<T>(&self) -> BpiResult<TransportEnvelope<T>>
    where
        T: DeserializeOwned,
    {
        let header: HeaderProbe<'_> = serde_json::from_slice(&self.body)
            .map_err(|source| BpiError::response_decode(source, self.body.clone()))?;
        // 风控短路：赶在把 `data` 解进 `T` **之前**返回。理由有两条，缺一不可：
        //  1. 正确性——`code=0` 的伪装成功响应若继续解码，会被解成"结构完整但业务
        //     字段为空"的正常 payload（`T` 没有 `v_voucher` 字段，serde 静默丢弃），
        //     风控就此被吞掉，而调用方拿到的是一份看起来毫无异常的空数据；
        //  2. 开销——省掉一次注定无用的 `data` 解析。
        if let Some(voucher) = header.voucher() {
            V_VOUCHER_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            tracing::warn!("检测到风控凭证 data.v_voucher（伪装成功响应），需 gaia 人机验证后重放");
            return Err(BpiError::risk_control(voucher));
        }
        let code = header.code();
        let envelope = if code == 0 {
            serde_json::from_slice(&self.body)
                .map_err(|source| BpiError::response_decode(source, self.body.clone()))?
        } else {
            ApiEnvelope {
                code,
                data: None,
                message: header.message(),
                status: header.status,
            }
        };
        let mut metadata = self.metadata.clone();
        metadata.api_code = Some(envelope.code);

        Ok(TransportEnvelope { metadata, envelope })
    }

    /// 若响应 `data.v_voucher` 非空则返回风控凭证。
    ///
    /// 风控接口在成功响应（`code=0`）的 payload 里携带 `v_voucher`，宿主可用它
    /// 走 [`crate::misc::gaia`] 的 `gaia_vgate_register` / `gaia_vgate_validate`
    /// 换取 gaia_vtoken。
    ///
    /// 正常路径**不需要**调用它——[`Self::decode_api_envelope`] 在类型化解码前就
    /// 完成凭证探测，命中即返回 [`BpiError::RiskControl`]。此方法只给"只想看凭证、
    /// 不做类型化解码"的诊断场景使用。
    ///
    /// 实现刻意不用 `from_slice::<serde_json::Value>`：那会把整个响应建成一棵
    /// `Value` 树（`playurl` 动辄数百 KB），只为读一个字符串。改用只认 `v_voucher`
    /// 的探测结构后，serde 跳过其余字段而不分配。
    pub fn v_voucher(&self) -> Option<String> {
        serde_json::from_slice::<HeaderProbe<'_>>(&self.body)
            .ok()
            .and_then(|header| header.voucher())
    }
}

impl<T> TransportEnvelope<T> {
    /// 如果此 envelope 表示成功的 API 响应，则返回它。
    pub fn ensure_success(self) -> BpiResult<Self> {
        Ok(Self {
            metadata: self.metadata,
            envelope: self.envelope.ensure_success()?,
        })
    }

    /// 从成功的 API 响应中提取必需 payload。
    pub fn into_payload(self) -> BpiResult<TransportPayload<T>> {
        let Self { metadata, envelope } = self.ensure_success()?;
        let payload = envelope.data.ok_or(crate::BpiError::MissingData)?;

        Ok(TransportPayload { metadata, payload })
    }

    /// 从成功的 API 响应中提取可选 payload。
    pub fn into_optional_payload(self) -> BpiResult<TransportOptionalPayload<T>> {
        let Self { metadata, envelope } = self.ensure_success()?;

        Ok(TransportOptionalPayload {
            metadata,
            payload: envelope.data,
        })
    }

    /// 成功校验后返回已解码的 API envelope。
    pub fn into_api_envelope(self) -> BpiResult<crate::response::ApiEnvelope<T>> {
        Ok(self.ensure_success()?.envelope)
    }
}

/// 必需 API payload，以及提取前观察到的响应元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportPayload<T> {
    pub metadata: ResponseMetadata,
    pub payload: T,
}

/// 可选 API payload，以及提取前观察到的响应元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransportOptionalPayload<T> {
    pub metadata: ResponseMetadata,
    pub payload: Option<T>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Payload {
        value: u64,
    }

    #[test]
    fn decode_api_envelope_preserves_response_metadata_and_api_code() -> BpiResult<()> {
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"{ "code": 0, "data": { "value": 42 } }"#),
        };

        let decoded = response.decode_api_envelope::<Payload>()?;

        assert_eq!(decoded.metadata.status, 200);
        assert_eq!(decoded.metadata.api_code, Some(0));
        assert_eq!(decoded.envelope.data.unwrap().value, 42);
        Ok(())
    }

    #[test]
    fn transport_envelope_into_payload_returns_payload_with_metadata() -> BpiResult<()> {
        let decoded = success_response().decode_api_envelope::<Payload>()?;

        let payload = decoded.into_payload()?;

        assert_eq!(payload.metadata.api_code, Some(0));
        assert_eq!(payload.payload.value, 42);
        Ok(())
    }

    #[test]
    fn transport_envelope_into_payload_returns_api_error() {
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"{ "code": -101, "message": "not logged in" }"#),
        };

        let err = response
            .decode_api_envelope::<Payload>()
            .and_then(TransportEnvelope::into_payload)
            .unwrap_err();

        assert!(matches!(err, BpiError::Api { code: -101, .. }));
    }

    #[test]
    fn transport_envelope_prioritizes_api_error_over_incompatible_error_payload() {
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(
                br#"{ "code": -352, "message": "risk control", "data": { "ga_data": null } }"#,
            ),
        };

        let err = response
            .decode_api_envelope::<Payload>()
            .and_then(TransportEnvelope::into_payload)
            .unwrap_err();

        assert!(matches!(err, BpiError::Api { code: -352, .. }));
        assert!(err.is_risk_control());
    }

    #[test]
    fn transport_envelope_into_optional_payload_allows_empty_success() -> BpiResult<()> {
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"{ "code": 0, "message": "0" }"#),
        };

        let payload = response
            .decode_api_envelope::<Payload>()?
            .into_optional_payload()?;

        assert_eq!(payload.metadata.api_code, Some(0));
        assert!(payload.payload.is_none());
        Ok(())
    }

    #[test]
    fn decode_api_envelope_preserves_body_when_payload_model_does_not_match() {
        let body = Bytes::from_static(br#"{ "code": 0, "data": { "value": -1000 } }"#);
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: body.clone(),
        };

        let err = response.decode_api_envelope::<Payload>().unwrap_err();

        assert_eq!(err.response_body(), Some(body.as_ref()));
    }

    #[test]
    fn v_voucher_returns_risk_control_voucher_from_payload() {
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(
                br#"{ "code": 0, "message": "0", "data": { "v_voucher": "voucher-abc" } }"#,
            ),
        };

        assert_eq!(response.v_voucher(), Some("voucher-abc".to_string()));
    }

    #[test]
    fn v_voucher_ignores_empty_or_absent_voucher() {
        let no_voucher = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"{ "code": 0, "data": { "keyword": "rust" } }"#),
        };
        assert_eq!(no_voucher.v_voucher(), None);

        let empty_voucher = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"{ "code": 0, "data": { "v_voucher": "" } }"#),
        };
        assert_eq!(empty_voucher.v_voucher(), None);
    }

    #[test]
    fn v_voucher_returns_none_for_non_json_body() {
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"not json"#),
        };

        assert_eq!(response.v_voucher(), None);
    }

    // ---------- 风控凭证检测（全接口默认生效） ----------

    fn json_response(body: &'static [u8]) -> TransportResponse {
        TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(body),
        }
    }

    /// 风控的**伪装成功**形态：`code=0`，`data` 结构完整但业务字段被清空，只多出
    /// 一个 `v_voucher`。漏检的后果不是报错，而是宿主拿到一份"看起来毫无异常"的
    /// 空数据——比报错难查得多。
    #[test]
    fn disguised_success_with_voucher_is_short_circuited_to_risk_control() {
        let err = json_response(
            br#"{ "code": 0, "message": "0",
                 "data": { "v_voucher": "voucher-abc", "items": [] } }"#,
        )
        .decode_api_envelope::<Payload>()
        .unwrap_err();

        assert!(err.is_risk_control());
        assert_eq!(err.v_voucher(), Some("voucher-abc"));
        assert_eq!(
            err.risk_recovery(),
            Some(crate::RiskRecovery::GaiaChallenge)
        );
    }

    /// 误报防护。检测是全接口默认行为，放宽任何一条都会把正常业务数据判成风控
    /// ——那比漏检更糟（正常功能直接不可用）。
    ///
    /// 断言的是"结果不是 `RiskControl`"而非"解码成功"：清单里几条 `data` 并不匹配
    /// [`Payload`]（那是故意的，见 `v_voucher` 非字符串那条），解码失败是正确行为，
    /// 但它必须以解码错误的面目失败，而不是伪装成风控。
    #[test]
    fn ordinary_responses_are_never_flagged_as_risk_control() {
        for body in [
            &br#"{ "code": 0, "data": { "value": 42 } }"#[..],
            &br#"{ "code": 0, "data": null }"#[..],
            &br#"{ "code": 0, "message": "0" }"#[..],
            // 空串占位不算凭证。
            &br#"{ "code": 0, "data": { "v_voucher": "" } }"#[..],
            // v_voucher 是数字而非字符串时也不该误判（探测只认字符串）。
            &br#"{ "code": 0, "data": { "v_voucher": 12345 } }"#[..],
            // 正常业务错误。
            &br#"{ "code": -101, "message": "not logged in" }"#[..],
            &br#"{ "code": -404, "message": "nope" }"#[..],
        ] {
            match json_response(body).decode_api_envelope::<Payload>() {
                Ok(_) => {}
                Err(err) => assert!(
                    !err.is_risk_control(),
                    "{} 不应被判为风控，实际得到 {err}",
                    String::from_utf8_lossy(body)
                ),
            }
        }
    }

    /// 非 JSON 响应（图片二进制、HTML 错误页）不能因为解析失败而被当成风控。
    #[test]
    fn non_json_body_is_a_decode_error_not_risk_control() {
        let err = json_response(b"<html>404</html>")
            .decode_api_envelope::<Payload>()
            .unwrap_err();

        assert!(!err.is_risk_control(), "非 JSON 不该判为风控");
    }

    /// 与"code != 0 不解析 data"策略的交互：`data` 形态与模型不符时，真实业务码
    /// 必须胜出（否则风控/业务错误会被解码错误掩盖）。
    #[test]
    fn error_code_wins_over_incompatible_payload_shape() {
        let err = json_response(br#"{ "code": 87008, "message": "blocked", "data": { "x": 1 } }"#)
            .decode_api_envelope::<Payload>()
            .and_then(TransportEnvelope::into_payload)
            .unwrap_err();

        assert!(err.is_risk_control());
        assert_eq!(err.code(), Some(87008));
    }

    /// 凭证检测不能因为 `data` 体积大而失效（探测只取一个字段，其余跳过）。
    #[test]
    fn voucher_is_detected_regardless_of_payload_size() {
        let filler = "x".repeat(4096);
        let body =
            format!(r#"{{ "code": 0, "data": {{ "blob": "{filler}", "v_voucher": "v-big" }} }}"#);
        let response = TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from(body.into_bytes()),
        };

        let err = response.decode_api_envelope::<Payload>().unwrap_err();
        assert_eq!(err.v_voucher(), Some("v-big"));
    }

    #[test]
    fn voucher_hit_counter_increases_only_on_detection() {
        let before = risk_control_voucher_hits();

        assert!(
            json_response(br#"{ "code": 0, "data": { "value": 1 } }"#)
                .decode_api_envelope::<Payload>()
                .is_ok()
        );
        assert_eq!(risk_control_voucher_hits(), before, "正常响应不应计数");

        let _ = json_response(br#"{ "code": 0, "data": { "v_voucher": "v" } }"#)
            .decode_api_envelope::<Payload>();
        assert_eq!(risk_control_voucher_hits(), before + 1, "检出风控应计数");
    }

    #[test]
    fn ordinary_json_decode_error_does_not_expose_response_body() {
        let err = BpiError::from(serde_json::from_slice::<serde_json::Value>(b"{").unwrap_err());

        assert!(err.response_body().is_none());
    }

    fn success_response() -> TransportResponse {
        TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(12),
                api_code: None,
            },
            body: Bytes::from_static(br#"{ "code": 0, "data": { "value": 42 } }"#),
        }
    }
}
