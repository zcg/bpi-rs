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
    #[deprecated(since = "0.2.5", note = "v_voucher 检测已并入解码层")]
    fn send_bpi_payload_gaia<T>(
        self,
        operation_name: &str,
    ) -> impl std::future::Future<Output = Result<T, BpiError>> + Send
    where
        Self: Sized + Send,
        T: DeserializeOwned;

    fn log_url(self, operation_name: &str) -> Self;
}

pub use crate::transport::response::risk_control_voucher_hits;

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
    use crate::{ApiEnvelope, BpiError, BpiResult};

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

    /// 风控检测现在发生在解码层（`TransportResponse::decode_api_envelope`），
    /// 对**所有** `send_bpi_*` 端到端生效。此处只验证"必需 payload"这条主路径
    /// 确实会把伪装成功响应转成 `RiskControl` 而不是解成空数据。
    ///
    /// 风控检测自身的边界用例（误报防护 / 非 JSON / 计数器）见
    /// `transport::response` 的同名测试组——检测逻辑只有一份，放在它自己的模块
    /// 里测才不会随着调用点增减而漏。
    #[test]
    fn disguised_risk_control_response_becomes_risk_control_error() {
        let err = decode_bpi_payload_response::<Payload>(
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

    /// 同样要盖住"可选 payload"路径——它历史上是另一条 `send_bpi_*`，最容易在
    /// 只改主路径时被漏掉。
    #[test]
    fn disguised_risk_control_response_becomes_risk_control_error_on_optional_path() {
        let err = decode_bpi_optional_payload_response::<Payload>(
            "unit",
            &response(br#"{ "code": 0, "data": { "v_voucher": "voucher-abc" } }"#),
        )
        .unwrap_err();

        assert!(err.is_risk_control());
        assert_eq!(err.v_voucher(), Some("voucher-abc"));
    }

    /// `code != 0` 且带凭证时，必须保住凭证——否则 `code != 0` 不再解析 `data`
    /// 的解码策略会把恢复凭据一并丢掉，客户端就再也走不了 gaia 换票链。
    #[test]
    fn risk_voucher_survives_error_code_short_circuit() {
        let err = decode_bpi_payload_response::<Payload>(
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
