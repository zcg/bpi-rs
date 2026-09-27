#[cfg(feature = "manga")]
use crate::response::ApiEnvelope;
use crate::{
    BpiError,
    transport::{ReqwestTransport, TransportEnvelope, TransportResponse},
};
use reqwest::RequestBuilder;
use serde::de::DeserializeOwned;
use tokio::time::Instant;
use tracing;

pub trait BilibiliRequest {
    fn with_bilibili_headers(self) -> Self;
    fn with_user_agent(self) -> Self;

    fn send_request(
        self,
        operation_name: &str,
    ) -> impl std::future::Future<Output = Result<bytes::Bytes, BpiError>> + Send;

    /// 发送 payload 请求。
    ///
    /// 所有 payload 请求都检测响应 `data.v_voucher` 风控凭证：风控接口会**伪装成
    /// 成功响应**（`code=0`），仅在 payload 里携带 `v_voucher`。检测到后返回
    /// [`BpiError::RiskControl`]，宿主据此发起 gaia 人机验证并通过
    /// [`crate::BpiClient::set_gaia_vtoken`] 注入凭证后重放请求。
    ///
    /// 检测是**全接口默认行为**，不需要逐个端点显式开启——风控不挑接口，把它
    /// 做成需要单独调用的变体（历史形态 `send_bpi_payload_gaia`）等于默认漏检，
    /// 而漏检的表现是"数据静默变空"，比报错更难排查。
    fn send_bpi_payload<T>(
        self,
        operation_name: &str,
    ) -> impl std::future::Future<Output = Result<T, BpiError>> + Send
    where
        Self: Sized + Send,
        T: DeserializeOwned;

    fn send_bpi_optional_payload<T>(
        self,
        operation_name: &str,
    ) -> impl std::future::Future<Output = Result<Option<T>, BpiError>> + Send
    where
        Self: Sized + Send,
        T: DeserializeOwned;

    /// [`Self::send_bpi_payload`] 的旧名（曾只用于需要风控检测的端点）。
    ///
    /// 风控检测现在是全接口默认行为，两个方法行为完全一致。保留它只为不打断
    /// 既有调用点，**新代码不要用**——保留一个语义重复的方法，只会让下一个人
    /// 误以为"默认不检测、这个才检测"。
    #[deprecated(since = "0.2.5", note = "v_voucher 检测已并入 send_bpi_payload")]
    fn send_bpi_payload_gaia<T>(
        self,
        operation_name: &str,
    ) -> impl std::future::Future<Output = Result<T, BpiError>> + Send
    where
        Self: Sized + Send,
        T: DeserializeOwned;

    fn log_url(self, operation_name: &str) -> Self;
}

/// 本进程累计检测到 `v_voucher` 风控凭证的次数。
///
/// `v_voucher` 的响应是**伪装成功**（`code=0`）：宿主若不显式检测，拿到的就是
/// 一份结构完整但内容为空的正常数据，排查时看不出任何异常。把命中次数做成可查询
/// 状态，宿主才能在出问题时第一时间确认"这是风控，不是接口变更"。
pub fn risk_control_voucher_hits() -> u64 {
    V_VOUCHER_HITS.load(std::sync::atomic::Ordering::Relaxed)
}

static V_VOUCHER_HITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl BilibiliRequest for RequestBuilder {
    /// UserAgent + Referer + Origin
    fn with_bilibili_headers(self) -> Self {
        self.with_user_agent()
            .header("Referer", "https://www.bilibili.com/")
            .header("Origin", "https://www.bilibili.com")
    }

    fn with_user_agent(self) -> Self {
        self.header(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36"
        )
    }

    async fn send_request(self, operation_name: &str) -> Result<bytes::Bytes, BpiError> {
        ReqwestTransport::send_request_builder(self, operation_name)
            .await
            .map(|response| response.body)
    }

    async fn send_bpi_payload<T>(self, operation_name: &str) -> Result<T, BpiError>
    where
        T: DeserializeOwned,
    {
        let start = Instant::now();
        let response =
            ReqwestTransport::send_request_builder(self.log_url(operation_name), operation_name)
                .await?;
        reject_risk_control_voucher(operation_name, &response)?;
        let result = decode_bpi_payload_response(operation_name, &response)?;

        log_success(operation_name, start);
        Ok(result)
    }

    async fn send_bpi_optional_payload<T>(self, operation_name: &str) -> Result<Option<T>, BpiError>
    where
        T: DeserializeOwned,
    {
        let start = Instant::now();
        let response =
            ReqwestTransport::send_request_builder(self.log_url(operation_name), operation_name)
                .await?;
        reject_risk_control_voucher(operation_name, &response)?;
        let result = decode_bpi_optional_payload_response(operation_name, &response)?;

        log_success(operation_name, start);
        Ok(result)
    }

    async fn send_bpi_payload_gaia<T>(self, operation_name: &str) -> Result<T, BpiError>
    where
        T: DeserializeOwned,
    {
        self.send_bpi_payload(operation_name).await
    }

    fn log_url(self, operation_name: &str) -> Self {
        tracing::info!("开始请求 {}", operation_name);

        self
    }
}

#[cfg(feature = "manga")]
pub(crate) async fn send_bpi_envelope<T>(
    request: RequestBuilder,
    operation_name: &str,
) -> Result<ApiEnvelope<T>, BpiError>
where
    T: DeserializeOwned,
{
    let start = Instant::now();
    let response =
        ReqwestTransport::send_request_builder(request.log_url(operation_name), operation_name)
            .await?;
    reject_risk_control_voucher(operation_name, &response)?;
    let result = decode_bpi_envelope_response(operation_name, &response)?;

    log_success(operation_name, start);
    Ok(result)
}

#[cfg(feature = "manga")]
fn decode_bpi_envelope_response<T>(
    operation_name: &str,
    response: &TransportResponse,
) -> Result<ApiEnvelope<T>, BpiError>
where
    T: DeserializeOwned,
{
    decode_bpi_transport_response(operation_name, response, |decoded| {
        decoded.into_api_envelope()
    })
}

fn decode_bpi_payload_response<T>(
    operation_name: &str,
    response: &TransportResponse,
) -> Result<T, BpiError>
where
    T: DeserializeOwned,
{
    decode_bpi_transport_response(operation_name, response, |decoded| {
        decoded.into_payload().map(|payload| payload.payload)
    })
}

/// 响应携带 `data.v_voucher` 时转成 [`BpiError::RiskControl`]。
///
/// **为什么放在解码之前、且对所有接口生效**：风控的伪装形态是 `code=0` + 结构
/// 完整但内容为空的 `data`（外加一个 `v_voucher`）。若等到解码失败才发现，宿主
/// 拿到的是 `MissingData` 或"字段缺失"这类**指向错误方向**的错误信息——真实原因
/// （需要人机验证）被彻底掩盖。检测必须发生在任何类型化解码之前。
///
/// 代价是每个响应多解析一次 JSON（[`TransportResponse::v_voucher`]）。这是有意的
/// 权衡：多一次 JSON 解析换取"风控永不被静默吞掉"，方向明确。652 份契约 fixture
/// 中仅 1 份含 `v_voucher`（且确为风控响应），说明正常响应不会误触发。
fn reject_risk_control_voucher(
    operation_name: &str,
    response: &TransportResponse,
) -> Result<(), BpiError> {
    let Some(voucher) = response.v_voucher() else {
        return Ok(());
    };
    V_VOUCHER_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    tracing::warn!(
        operation_name,
        "检测到风控凭证 data.v_voucher（伪装成功响应），需 gaia 人机验证后重放"
    );
    Err(BpiError::risk_control(voucher))
}

fn decode_bpi_optional_payload_response<T>(
    operation_name: &str,
    response: &TransportResponse,
) -> Result<Option<T>, BpiError>
where
    T: DeserializeOwned,
{
    decode_bpi_transport_response(operation_name, response, |decoded| {
        decoded
            .into_optional_payload()
            .map(|payload| payload.payload)
    })
}

fn decode_bpi_transport_response<T, R>(
    operation_name: &str,
    response: &TransportResponse,
    extract: impl FnOnce(TransportEnvelope<T>) -> Result<R, BpiError>,
) -> Result<R, BpiError>
where
    T: DeserializeOwned,
{
    match response.decode_api_envelope::<T>().and_then(extract) {
        Ok(result) => Ok(result),
        Err(err) => {
            match &err {
                BpiError::Decode { source } => log_decode_error(operation_name, source),
                BpiError::ResponseDecode { error } => {
                    log_decode_error(operation_name, error.source_error());
                }
                _ => tracing::error!("{} API错误: {}", operation_name, err),
            }
            Err(err)
        }
    }
}

fn log_success(operation_name: &str, start: Instant) {
    let duration = start.elapsed();
    tracing::info!("{} 请求成功，耗时: {:.2?}", operation_name, duration);
}

fn log_decode_error(operation_name: &str, error: &serde_json::Error) {
    tracing::error!(
        "{} JSON解析失败 (类别:{:?} 原因:{} 行:{} 列:{})",
        operation_name,
        error.classify(),
        crate::err::error::safe_decode_reason(error),
        error.line(),
        error.column()
    );
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bytes::Bytes;
    use serde::Deserialize;

    use super::*;
    use crate::transport::{ResponseMetadata, TransportResponse};
    use crate::{BpiError, BpiResult};

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct Payload {
        value: u64,
    }

    #[test]
    fn decode_bpi_payload_response_returns_required_payload() -> BpiResult<()> {
        let payload = decode_bpi_payload_response::<Payload>(
            "unit",
            &response(br#"{ "code": 0, "data": { "value": 42 } }"#),
        )?;

        assert_eq!(payload.value, 42);
        Ok(())
    }

    #[test]
    fn decode_bpi_payload_response_rejects_missing_required_payload() {
        let err = decode_bpi_payload_response::<Payload>(
            "unit",
            &response(br#"{ "code": 0, "message": "0" }"#),
        )
        .unwrap_err();

        assert!(matches!(err, BpiError::MissingData));
    }

    #[test]
    fn decode_bpi_optional_payload_response_allows_missing_payload() -> BpiResult<()> {
        let payload = decode_bpi_optional_payload_response::<Payload>(
            "unit",
            &response(br#"{ "code": 0, "message": "0" }"#),
        )?;

        assert!(payload.is_none());
        Ok(())
    }

    #[derive(Debug, Deserialize, PartialEq, Eq)]
    struct TemporaryPayload {
        value: i64,
    }

    #[test]
    fn response_decode_body_can_be_reparsed_with_temporary_payload() -> BpiResult<()> {
        let err = decode_bpi_payload_response::<Payload>(
            "unit",
            &response(br#"{ "code": 0, "data": { "value": -1000 } }"#),
        )
        .unwrap_err();
        let body = err.response_body().ok_or(BpiError::MissingData)?;

        let temporary = ApiEnvelope::<TemporaryPayload>::from_slice(body)?.into_payload()?;

        assert_eq!(temporary.value, -1000);
        Ok(())
    }

    /// 风控的**伪装成功**形态：`code=0`，`data` 结构完整但业务字段被清空，
    /// 只多出一个 `v_voucher`。这类响应若漏检，宿主的下场是"页面空白且没有任何
    /// 错误提示"——比报错难查得多。
    #[test]
    fn disguised_risk_control_response_is_rejected_before_decoding() {
        let err = reject_risk_control_voucher(
            "unit",
            &response(
                br#"{ "code": 0, "message": "0",
                     "data": { "v_voucher": "voucher-abc", "items": [] } }"#,
            ),
        )
        .unwrap_err();

        assert!(err.is_risk_control());
        assert_eq!(err.v_voucher(), Some("voucher-abc"));
        assert_eq!(
            err.risk_recovery(),
            Some(crate::RiskRecovery::GaiaChallenge)
        );
    }

    /// 误报防护：正常成功响应必须原样放行。检测多解析一次 JSON，若这里放宽，
    /// 就会把正常业务数据判成风控。
    #[test]
    fn normal_success_responses_pass_risk_control_gate() {
        for body in [
            &br#"{ "code": 0, "data": { "value": 42 } }"#[..],
            &br#"{ "code": 0, "data": null }"#[..],
            &br#"{ "code": 0, "data": { "v_voucher": "" } }"#[..],
            &br#"{ "code": 0, "message": "0" }"#[..],
        ] {
            assert!(
                reject_risk_control_voucher("unit", &response(body)).is_ok(),
                "{} 应放行",
                String::from_utf8_lossy(body)
            );
        }
    }

    /// 业务错误响应带 v_voucher 时也应被识别为风控——真实抓包里 -352 就常与
    /// v_voucher 同时出现。
    #[test]
    fn error_response_with_voucher_is_also_flagged_as_risk_control() {
        let err = reject_risk_control_voucher(
            "unit",
            &response(
                br#"{ "code": -352, "message": "risk control",
                     "data": { "v_voucher": "voucher-xyz" } }"#,
            ),
        )
        .unwrap_err();

        assert!(err.is_risk_control());
        assert_eq!(err.v_voucher(), Some("voucher-xyz"));
    }

    /// 非 JSON 响应（图片/HTML 错误页）不能因为解析失败而误判成风控。
    #[test]
    fn non_json_response_is_not_flagged_as_risk_control() {
        assert!(
            reject_risk_control_voucher("unit", &response(b"<html>404</html>")).is_ok(),
            "非 JSON 响应不应被判为风控"
        );
    }

    #[test]
    fn voucher_hit_counter_increases_only_on_detection() {
        let before = risk_control_voucher_hits();

        assert!(
            reject_risk_control_voucher("unit", &response(br#"{ "code": 0, "data": {} }"#)).is_ok()
        );
        assert_eq!(risk_control_voucher_hits(), before, "正常响应不应计数");

        let _ = reject_risk_control_voucher(
            "unit",
            &response(br#"{ "code": 0, "data": { "v_voucher": "v" } }"#),
        );
        assert_eq!(risk_control_voucher_hits(), before + 1, "检出风控应计数");
    }

    fn response(body: &'static [u8]) -> TransportResponse {
        TransportResponse {
            metadata: ResponseMetadata {
                status: 200,
                duration: Duration::from_millis(1),
                api_code: None,
            },
            body: Bytes::from_static(body),
        }
    }
}
