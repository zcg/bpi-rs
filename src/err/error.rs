use std::fmt;

use bytes::Bytes;
use serde::Serialize;
use thiserror::Error;

/// HTTP 响应模型解码失败时保留的可恢复上下文。
///
/// 调试和错误格式化只显示响应长度，不会输出原始响应内容。调用方可以通过
/// [`BpiError::response_body`] 显式取得响应字节并使用临时模型重新解析。
pub struct ResponseDecodeError {
    source: serde_json::Error,
    body: Bytes,
}

impl ResponseDecodeError {
    pub(crate) fn new(source: serde_json::Error, body: Bytes) -> Self {
        // 诊断辅助：把原始响应转存临时文件（覆盖写，只保留最近一次失败），
        // 供宿主离线比对"模型期望 vs 实际响应"。错误字符串本身仍按设计脱敏
        //（不携带响应内容），文件是显式的本地诊断产物。
        let dump = std::env::temp_dir().join("bili-rs-last-decode-fail.json");
        let _ = std::fs::write(&dump, &body);
        Self { source, body }
    }

    pub(crate) fn source_error(&self) -> &serde_json::Error {
        &self.source
    }

    fn response_body(&self) -> &[u8] {
        &self.body
    }
}

impl fmt::Debug for ResponseDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResponseDecodeError")
            .field("category", &self.source.classify())
            .field("line", &self.source.line())
            .field("column", &self.source.column())
            .field(
                "response_body",
                &format_args!("<redacted: {} bytes>", self.body.len()),
            )
            .finish()
    }
}

impl fmt::Display for ResponseDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // 按脱敏契约只报分类/行列号 + **可安全入日志的原因**；原始响应已由
        // `new` 转存 %TEMP%\bili-rs-last-decode-fail.json 供离线比对。
        //
        // 原因（如 `missing field \`is_lock\``）对定位协议漂移是必需的：旧版只
        // 打分类/行列号，一个字段定义错误会退化成无法行动的
        // `failed to decode response (Data) at line 1 column 689`。
        write!(
            formatter,
            "failed to decode response ({:?}: {}) at line {} column {}",
            self.source.classify(),
            safe_decode_reason(&self.source),
            self.source.line(),
            self.source.column()
        )
    }
}

/// 从 [`serde_json::Error`] 提取**可安全写入日志**的原因摘要。
///
/// serde 的 `Data` 类错误会带上字段名（`missing field \`is_lock\``）或类型名
/// （`invalid type: null, expected a sequence`）——这些正是定位协议漂移所需的
/// 信息，且不含响应内容。但 `invalid type: string "…", expected u8` 这种会
/// **内嵌响应值**，所以这里截掉行列号尾巴，并把所有双引号字面量替换成
/// `<redacted>`。反引号包裹的字段名/类型名按 serde 约定保留。
pub(crate) fn safe_decode_reason(error: &serde_json::Error) -> String {
    let text = error.to_string();
    let head = text.split(" at line ").next().unwrap_or(&text).to_string();

    redact_string_literals(&head)
}

/// 把所有 `"…"` 字面量（含转义）替换成 `"<redacted>"`。
fn redact_string_literals(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find('"') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match find_closing_quote(after) {
            Some(end) => {
                out.push_str("\"<redacted>\"");
                rest = &after[end + 1..];
            }
            None => {
                // 引号未闭合：剩余部分整体不再回显
                return out;
            }
        }
    }

    out.push_str(rest);
    out
}

/// 返回 `s` 中第一个未被 `\` 转义的 `"` 的**字节**下标。
///
/// 只对 ASCII `"` / `\` 做判断，因此返回值总是字符边界。
fn find_closing_quote(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return Some(i),
            _ => i += 1,
        }
    }

    None
}

impl std::error::Error for ResponseDecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// 错误类型分类
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ErrorCategory {
    /// 权限认证类错误
    Auth,
    /// 请求参数类错误
    Request,
    /// 服务器类错误
    Server,
    /// 业务逻辑类错误
    Business,
    /// 网络类错误
    Network,
    /// **风控判定**：服务端对本客户端下了风控结论（-352/-412/-799/85008/87008）。
    ///
    /// 独立成类而不是塞进 `Request`/`Business`，是为了让宿主能只针对这一类
    /// 做恢复动作（退避重试 / 补设备指纹 / gaia 人机验证），而不误伤真正的
    /// 业务失败——例如 `87008` 与 `code=0` 的"稿件不可见"在业务上都叫"失败"，
    /// 但只有前者值得弹验证、重放请求。
    RiskControl,
    /// 未知错误
    Unknown,
}

impl ErrorCategory {
    /// 该分类是否为风控判定。
    ///
    /// 风控码（-352/-412/-799/85008/87008）在映射表里归入本分类，因此这里
    /// 是"按分类判定"而非"按码判定"——码表扩充时不必再回来改 `is_risk_control`。
    pub fn is_risk_control(&self) -> bool {
        matches!(self, ErrorCategory::RiskControl)
    }
}

/// 宿主遇到风控时**建议采取的恢复动作**。
///
/// 存在的意义是把"识别"和"处置"分开：`is_risk_control()` 只回答是不是风控，
/// 而同一个风控码在不同客户端上该做的事完全不同——限流该退避重试，IP 被拦
/// 客户端侧根本修不了。让调用方自己判码，等于把这个知识在每个宿主里重写一遍
/// （且必然漏码）。本枚举由 [`BpiError::risk_recovery`] 依据风控形态给出。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum RiskRecovery {
    /// 退避后重放原请求即可，**不需要打扰用户**。
    ///
    /// 对应限流族（-799 / 85008 / 87008）：请求过于频繁或账号行为被判定异常，
    /// 服务端没有下发任何凭证。这类码的正解是"等一会儿再试"，弹窗是错的。
    BackoffAndRetry,

    /// 重建设备指纹（补 buvid3/buvid4、重新取 WBI key）后重放。
    ///
    /// 对应 -352：绝大多数情况是游客态缺 buvid 或 WBI key 过期，属可自愈问题。
    RefreshFingerprint,

    /// 走 gaia vGate 换票：注册 → 宿主完成人机验证 → 注入 `gaia_vtoken` → 重放。
    ///
    /// 对应带 `v_voucher` 的伪装成功响应。这是唯一能拿到恢复凭证的形态，
    /// 也因此是唯一**必须**由用户参与的恢复路径。
    GaiaChallenge,

    /// 客户端侧无自动恢复手段，只能提示用户（换网络 / 稍后再试）。
    ///
    /// 对应 -412 / HTTP 412：服务端按 IP 判定拦截，客户端换指纹、换 token 都无效。
    ManualOnly,
}

impl RiskRecovery {
    /// 该动作是否需要用户交互（宿主据此决定要不要弹窗）。
    pub fn requires_user(&self) -> bool {
        matches!(self, RiskRecovery::GaiaChallenge)
    }

    /// 该动作是否值得重放原请求（`ManualOnly` 重放无意义）。
    pub fn is_replayable(&self) -> bool {
        !matches!(self, RiskRecovery::ManualOnly)
    }
}

#[derive(Debug, Error, Serialize)]
pub enum BpiError {
    /// 网络请求失败
    #[error("网络请求失败: {message}")]
    Network { message: String },

    /// transport 层请求失败。
    #[error("transport request failed: {source}")]
    Transport {
        #[serde(skip)]
        source: reqwest::Error,
    },

    /// HTTP状态码错误
    #[error("HTTP请求失败，状态码: {status}")]
    Http { status: u16 },

    /// HTTP 状态错误。
    #[error("HTTP request failed with status {status}")]
    HttpStatus { status: u16 },

    /// JSON解析失败
    #[error("数据解析失败: {message}")]
    Parse { message: String },

    /// 客户端前置条件缺失（如未注入 `buvid3` 就连弹幕 WS）。
    ///
    /// 与 `MissingData` 分开：后者指"响应里没有 data"，是服务端行为；这里指
    /// 客户端自己没准备好，**补救动作由调用方决定**，所以必须带上原因。
    #[error("缺少前置条件: {reason}")]
    PrerequisiteMissing { reason: String },

    /// 响应解码失败。
    ///
    /// 原因经 `safe_decode_reason` 脱敏：保留字段名/类型名等定位信息，
    /// 抹掉可能内嵌响应值的字符串字面量。
    #[error(
        "failed to decode response: {} at line {} column {}",
        safe_decode_reason(.source),
        .source.line(),
        .source.column()
    )]
    Decode {
        #[serde(skip)]
        source: serde_json::Error,
    },

    /// HTTP 响应模型解码失败；原始响应可供调用方使用临时模型恢复。
    #[error(transparent)]
    ResponseDecode {
        #[serde(skip)]
        error: ResponseDecodeError,
    },

    /// API返回的业务错误
    #[error("API错误 [{code}]: {message}")]
    Api {
        code: i32,
        message: String,
        category: ErrorCategory,
    },

    /// 验证错误
    #[error("验证失败: {message}")]
    Authentication { message: String },

    /// 认证或授权错误。
    #[error("authentication failed: {message}")]
    Auth { message: String },

    /// # 参数错误
    #[error("参数错误 [{field}]: {message}")]
    InvalidParameter {
        field: &'static str,
        message: &'static str,
    },

    /// API 响应成功，但未包含必需的 payload 数据。
    #[error("missing response data")]
    MissingData,

    /// 接口在 `data` 中返回 `v_voucher`，请求触发风控。
    ///
    /// 恢复流程（对齐 PiliPlus `RequestUtils.validate`）：用 [`crate::misc::gaia`]
    /// 的 `gaia_vgate_register` 注册会话 → 宿主完成极验人机验证 →
    /// `gaia_vgate_validate` 得到 `grisk_id`（即 gaia_vtoken）→
    /// 调用 [`crate::BpiClient::set_gaia_vtoken`] 后重放原请求即自动恢复。
    #[error("触发风控，需 gaia 人机验证")]
    RiskControl { v_voucher: String },

    /// 当前解析器不支持该响应格式。
    #[error("unsupported response: {message}")]
    UnsupportedResponse { message: String },
}

impl BpiError {
    pub fn missing_csrf() -> Self {
        BpiError::InvalidParameter {
            field: "csrf",
            message: "缺少CSRF",
        }
    }

    pub fn missing_data() -> Self {
        BpiError::MissingData
    }

    /// 客户端侧前置条件缺失（如未注入 `buvid3` 就连弹幕 WS）。
    ///
    /// 与 [`Self::missing_data`] 分开：后者对应"响应里没有 data"，调用方无从
    /// 得知该做什么；这里必须把**补救动作**写进消息——缺前置条件时静默失败或
    /// 只报 `MissingData`，宿主既不知道是自己没配置，也无法行动。
    pub fn missing_prerequisite(reason: impl Into<String>) -> Self {
        BpiError::PrerequisiteMissing {
            reason: reason.into(),
        }
    }

    pub fn auth_required() -> Self {
        BpiError::Auth {
            message: "需要登录".to_string(),
        }
    }

    pub(crate) fn response_decode(source: serde_json::Error, body: Bytes) -> Self {
        Self::ResponseDecode {
            error: ResponseDecodeError::new(source, body),
        }
    }

    /// 创建风控错误（携带接口返回的 `v_voucher` 凭证）。
    pub fn risk_control(v_voucher: impl Into<String>) -> Self {
        BpiError::RiskControl {
            v_voucher: v_voucher.into(),
        }
    }
}

/// 生成Error的From实现
impl BpiError {
    /// 根据API错误码创建BpiError
    pub fn from_code(code: i32) -> Self {
        let message = super::code::get_error_message(code);
        let category = super::code::categorize_error(code);

        BpiError::Api {
            code,
            message,
            category,
        }
    }

    // 不在错误码表中的API错误
    pub fn from_code_message(code: i32, message: String) -> Self {
        let category = super::code::categorize_error(code);
        BpiError::Api {
            code,
            message,
            category,
        }
    }

    /// 从API响应创建BpiError
    pub fn from_api_response<T>(resp: crate::response::ApiEnvelope<T>) -> Self {
        if resp.code == 0 {
            return BpiError::Api {
                code: 0,
                message: "API返回成功状态但被当作错误处理".to_string(),
                category: ErrorCategory::Unknown,
            };
        }

        if resp.message.is_empty() || resp.message == "0" {
            Self::from_code(resp.code)
        } else {
            Self::from_code_message(resp.code, resp.message)
        }
    }
}

/// 获取错误属性
impl BpiError {
    /// 获取错误码
    pub fn code(&self) -> Option<i32> {
        match self {
            BpiError::Api { code, .. } => Some(*code),
            _ => None,
        }
    }

    /// 获取 HTTP 状态码
    pub fn http_status(&self) -> Option<u16> {
        match self {
            BpiError::Http { status } | BpiError::HttpStatus { status } => Some(*status),
            _ => None,
        }
    }

    /// 返回导致模型解码失败的原始 HTTP 响应。
    ///
    /// 只有从 transport 响应反序列化产生的 [`BpiError::ResponseDecode`] 才会返回
    /// `Some`。普通 JSON 解析错误不会伪装成可恢复的 HTTP 响应错误。
    pub fn response_body(&self) -> Option<&[u8]> {
        match self {
            Self::ResponseDecode { error } => Some(error.response_body()),
            _ => None,
        }
    }

    /// 返回风控错误携带的 `v_voucher` 凭证。
    ///
    /// 配合 [`crate::misc::gaia`] 的 `gaia_vgate_register` 发起人机验证。
    pub fn v_voucher(&self) -> Option<&str> {
        match self {
            BpiError::RiskControl { v_voucher } => Some(v_voucher),
            _ => None,
        }
    }

    /// 获取错误分类
    pub fn category(&self) -> ErrorCategory {
        match self {
            BpiError::Api { category, .. } => category.clone(),
            BpiError::Network { .. } => ErrorCategory::Network,
            BpiError::Transport { .. } => ErrorCategory::Network,
            BpiError::Http { .. } => ErrorCategory::Network,
            BpiError::HttpStatus { .. } => ErrorCategory::Network,
            BpiError::Parse { .. } => ErrorCategory::Request,
            BpiError::Decode { .. } => ErrorCategory::Request,
            BpiError::ResponseDecode { .. } => ErrorCategory::Request,
            BpiError::InvalidParameter { .. } => ErrorCategory::Request,
            BpiError::Authentication { .. } => ErrorCategory::Auth,
            BpiError::Auth { .. } => ErrorCategory::Auth,
            BpiError::MissingData => ErrorCategory::Request,
            BpiError::PrerequisiteMissing { .. } => ErrorCategory::Request,
            BpiError::RiskControl { .. } => ErrorCategory::RiskControl,
            BpiError::UnsupportedResponse { .. } => ErrorCategory::Request,
        }
    }
}

/// 错误创建函数
impl BpiError {
    /// 创建网络错误
    pub fn network(message: impl Into<String>) -> Self {
        BpiError::Network {
            message: message.into(),
        }
    }

    /// 创建HTTP错误
    pub fn http(status: u16) -> Self {
        BpiError::HttpStatus { status }
    }

    /// 创建解析错误
    pub fn parse(message: impl Into<String>) -> Self {
        BpiError::Parse {
            message: message.into(),
        }
    }

    /// 创建参数错误
    pub fn invalid_parameter(field: &'static str, message: &'static str) -> Self {
        BpiError::InvalidParameter { field, message }
    }

    pub fn auth(message: impl Into<String>) -> Self {
        BpiError::Auth {
            message: message.into(),
        }
    }

    /// 创建不支持响应错误。
    pub fn unsupported_response(message: impl Into<String>) -> Self {
        BpiError::UnsupportedResponse {
            message: message.into(),
        }
    }
}

/// 错误判断
impl BpiError {
    /// 判断是否需要用户登录
    pub fn requires_login(&self) -> bool {
        matches!(self.code(), Some(-101) | Some(-401) | Some(800501007))
            || matches!(self.http_status(), Some(401))
    }

    /// 判断是否为权限问题
    pub fn is_permission_error(&self) -> bool {
        matches!(self.category(), ErrorCategory::Auth)
            || matches!(self.code(), Some(-403) | Some(-4))
            || matches!(self.http_status(), Some(403))
    }

    /// 判断是否需要VIP权限
    pub fn requires_vip(&self) -> bool {
        matches!(self.code(), Some(-106) | Some(-650))
    }

    /// 判断是否为风控拦截。
    ///
    /// 覆盖两类来源：
    /// 1. **显式凭证**——`code=0` 但 `data.v_voucher` 非空的伪装成功响应
    ///    （见 [`BpiError::RiskControl`]），这是唯一能拿到恢复凭证的形态；
    /// 2. **业务码**——服务端直接判定失败。`-352` 指纹/签名不合规、`-412` IP 被拦、
    ///    `-799`/`85008`/`87008` 限流或账号行为异常。
    ///
    /// 判定只看"是不是风控"，**不看能不能自动恢复**——后者由
    /// [`BpiError::risk_recovery`] 给出建议动作。
    pub fn is_risk_control(&self) -> bool {
        matches!(self, BpiError::RiskControl { .. })
            || self.category().is_risk_control()
            // HTTP 412 由 transport 层产生，没有业务码、分类是 Network，必须
            // 单独判——否则风控在最常见的"网关直接 412"形态上会漏判。
            || matches!(self.http_status(), Some(412))
    }

    /// 判断是否为业务逻辑错误
    pub fn is_business_error(&self) -> bool {
        matches!(self.category(), ErrorCategory::Business)
    }

    /// 获取可写入契约的稳定语义错误标签
    pub fn semantic_error(&self) -> Option<&'static str> {
        if self.requires_login() {
            Some("requires_login")
        } else if self.requires_vip() {
            Some("requires_vip")
        } else if self.is_risk_control() {
            Some("risk_control")
        } else if self.is_permission_error() {
            Some("permission_denied")
        } else if self.is_business_error() {
            Some("business_error")
        } else {
            None
        }
    }

    /// 建议的恢复动作。
    ///
    /// [`BpiError::is_risk_control`] 回答"是不是风控"，本方法回答"该做什么"——
    /// 这是宿主选择**是否打扰用户**的依据。把两者分开，是为了让"静默重试能救"
    /// 和"必须人来点一下"成为可判定的两条路，而不是都退化成"弹窗"。
    pub fn risk_recovery(&self) -> Option<RiskRecovery> {
        // 带 v_voucher 的伪装成功响应：唯一能走完整 gaia 换票链的形态。
        if let BpiError::RiskControl { .. } = self {
            return Some(RiskRecovery::GaiaChallenge);
        }
        if !self.is_risk_control() {
            return None;
        }
        match self.code() {
            // 限流类：退避后重放即可，不该打扰用户。
            Some(-799) | Some(85008) | Some(87008) => Some(RiskRecovery::BackoffAndRetry),
            // 指纹类：多数情况是 buvid/UA 缺失或 WBI key 过期，重建后重放。
            Some(-352) => Some(RiskRecovery::RefreshFingerprint),
            // IP 被拦：换网络才有用，客户端侧无可自动修复的手段。
            Some(-412) => Some(RiskRecovery::ManualOnly),
            // 无业务码的风控只剩 HTTP 412（网关层拦截）。
            None if self.http_status() == Some(412) => Some(RiskRecovery::ManualOnly),
            // 码表未收录的风控码：退避重试是成本最低的尝试。
            _ => Some(RiskRecovery::BackoffAndRetry),
        }
    }
}

#[cfg(test)]
mod tests {
    use bytes::Bytes;

    use super::*;

    #[test]
    fn http_status_returns_status_for_legacy_and_current_http_variants() {
        assert_eq!(BpiError::Http { status: 412 }.http_status(), Some(412));
        assert_eq!(BpiError::http(403).http_status(), Some(403));
    }

    #[test]
    fn requires_login_recognizes_api_and_http_unauthorized_errors() {
        assert!(BpiError::from_code(-101).requires_login());
        assert!(BpiError::from_code(800501007).requires_login());
        assert!(BpiError::http(401).requires_login());
    }

    #[test]
    fn is_permission_error_recognizes_api_and_http_forbidden_errors() {
        assert!(BpiError::from_code(-403).is_permission_error());
        assert!(BpiError::http(403).is_permission_error());
    }

    #[test]
    fn is_risk_control_recognizes_api_and_http_risk_blocks() {
        assert!(BpiError::from_code(-352).is_risk_control());
        assert!(BpiError::from_code(-412).is_risk_control());
        assert!(BpiError::http(412).is_risk_control());
    }

    /// 限流族（87008/85008/-799）此前不在错误码表里，`is_risk_control()` 认不出，
    /// 而它们恰恰是客户端实际最常撞到的风控形态——漏判等于"被限流了却在提示
    /// 用户重试"，方向完全错。
    #[test]
    fn is_risk_control_recognizes_rate_limit_codes() {
        for code in [-799, 85008, 87008] {
            let err = BpiError::from_code(code);
            assert!(err.is_risk_control(), "code {code} 应判为风控");
            assert_eq!(err.semantic_error(), Some("risk_control"), "code {code}");
        }
    }

    #[test]
    fn non_risk_business_errors_are_not_classified_as_risk_control() {
        // 「稿件不可见」这类真实业务失败绝不能被卷进风控恢复流程：重放它没有意义，
        // 弹验证更会误导用户。
        for code in [-404, -403, -101, -650] {
            assert!(
                !BpiError::from_code(code).is_risk_control(),
                "code {code} 不应判为风控"
            );
            assert_eq!(BpiError::from_code(code).risk_recovery(), None);
        }
    }

    #[test]
    fn risk_control_error_exposes_v_voucher() {
        let err = BpiError::risk_control("voucher-abc");

        assert!(err.is_risk_control());
        assert_eq!(err.semantic_error(), Some("risk_control"));
        assert_eq!(err.category(), ErrorCategory::RiskControl);
        assert_eq!(err.v_voucher(), Some("voucher-abc"));
    }

    /// 分级的意义就在这里：限流绝不能弹窗（用户什么都做不了），只有带凭证的
    /// 伪装成功才值得让用户参与。
    #[test]
    fn risk_recovery_suggests_backoff_for_rate_limits_without_user_interaction() {
        for code in [-799, 85008, 87008] {
            let recovery = BpiError::from_code(code).risk_recovery();
            assert_eq!(recovery, Some(RiskRecovery::BackoffAndRetry), "code {code}");
            assert!(!recovery.unwrap().requires_user(), "code {code} 不该弹窗");
            assert!(recovery.unwrap().is_replayable(), "code {code} 应可重放");
        }
    }

    #[test]
    fn risk_recovery_suggests_fingerprint_refresh_for_352() {
        let recovery = BpiError::from_code(-352).risk_recovery();

        assert_eq!(recovery, Some(RiskRecovery::RefreshFingerprint));
        assert!(!recovery.unwrap().requires_user());
    }

    /// -412 是服务端按 IP 判定拦截：换 buvid、换 token 都是白费力气，重放只会
    /// 加深风控标记，必须明确告诉客户端"这条路走不通"。
    #[test]
    fn risk_recovery_marks_ip_blocks_as_manual_only() {
        for err in [BpiError::from_code(-412), BpiError::http(412)] {
            let recovery = err.risk_recovery();
            assert_eq!(recovery, Some(RiskRecovery::ManualOnly));
            assert!(!recovery.unwrap().is_replayable());
        }
    }

    #[test]
    fn risk_recovery_routes_voucher_errors_to_gaia_challenge() {
        let recovery = BpiError::risk_control("voucher-abc").risk_recovery();

        assert_eq!(recovery, Some(RiskRecovery::GaiaChallenge));
        assert!(recovery.unwrap().requires_user());
        assert!(recovery.unwrap().is_replayable());
    }

    #[test]
    fn risk_recovery_is_absent_for_non_risk_errors() {
        assert_eq!(BpiError::from_code(0).risk_recovery(), None);
        assert_eq!(BpiError::network("offline").risk_recovery(), None);
        assert_eq!(BpiError::http(500).risk_recovery(), None);
    }

    #[test]
    fn error_category_identifies_risk_control_codes() {
        assert!(ErrorCategory::RiskControl.is_risk_control());
        for category in [
            ErrorCategory::Auth,
            ErrorCategory::Request,
            ErrorCategory::Server,
            ErrorCategory::Business,
            ErrorCategory::Network,
            ErrorCategory::Unknown,
        ] {
            assert!(!category.is_risk_control(), "{category:?} 不该是风控");
        }
    }

    #[test]
    fn semantic_error_returns_stable_contract_labels() {
        assert_eq!(
            BpiError::from_code(-101).semantic_error(),
            Some("requires_login")
        );
        assert_eq!(
            BpiError::from_code(-106).semantic_error(),
            Some("requires_vip")
        );
        assert_eq!(
            BpiError::from_code(-352).semantic_error(),
            Some("risk_control")
        );
        assert_eq!(
            BpiError::from_code(-403).semantic_error(),
            Some("permission_denied")
        );
    }

    #[test]
    fn response_decode_debug_redacts_response_body() {
        let err = response_decode_error();

        assert!(!format!("{err:?}").contains("private-response-marker"));
    }

    #[test]
    fn response_decode_display_redacts_response_body() {
        let err = response_decode_error();

        assert!(!err.to_string().contains("private-response-marker"));
    }

    #[test]
    fn response_decode_display_keeps_reason_while_redacting_value() {
        let text = response_decode_error().to_string();

        // 值被抹掉，但"错在哪一类"必须留下——旧版只打分类/行列号，
        // 一个字段定义错误会退化成无法行动的裸 decode error。
        assert!(!text.contains("private-response-marker"), "{text}");
        assert!(
            text.contains(r#"invalid type: string "<redacted>""#),
            "{text}"
        );
    }

    #[test]
    fn safe_decode_reason_keeps_field_name_for_missing_field() {
        #[derive(Debug, serde::Deserialize)]
        struct Probe {
            #[allow(dead_code)]
            lan: String,
            #[allow(dead_code)]
            is_lock: bool,
        }

        let error = serde_json::from_slice::<Probe>(br#"{"lan":"zh-CN"}"#).unwrap_err();
        let reason = safe_decode_reason(&error);

        // 字段名是定位协议漂移的唯一线索，必须保留（dmView 的教训）
        assert!(reason.contains("missing field `is_lock`"), "{reason}");
        // 行列号由 Display 单独输出，原因里不重复
        assert!(!reason.contains("at line"), "{reason}");
    }

    #[test]
    fn redact_string_literals_handles_escapes_and_unterminated_quotes() {
        assert_eq!(
            redact_string_literals(r#"invalid type: string "a\"b", expected u8"#),
            r#"invalid type: string "<redacted>", expected u8"#
        );
        // 未闭合引号：后续内容整体不回显，避免半截值泄露
        assert_eq!(
            redact_string_literals(r#"invalid type: string "leak"#),
            "invalid type: string "
        );
        // 无反引号包裹的字段名不受影响
        assert_eq!(
            redact_string_literals("missing field `is_lock`"),
            "missing field `is_lock`"
        );
    }

    #[test]
    fn response_decode_serialization_redacts_response_body() -> Result<(), serde_json::Error> {
        let err = response_decode_error();
        let serialized = serde_json::to_string(&err)?;

        assert!(!serialized.contains("private-response-marker"));
        Ok(())
    }

    fn response_decode_error() -> BpiError {
        let source = serde_json::from_slice::<u64>(br#""private-response-marker""#).unwrap_err();
        BpiError::response_decode(
            source,
            Bytes::from_static(br#"{"secret":"private-response-marker"}"#),
        )
    }
}
