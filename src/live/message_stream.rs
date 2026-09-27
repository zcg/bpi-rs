//! 直播实时弹幕（WebSocket）
//!
//! 接入点：`getDanmuInfo` 拿 token + host_list → `wss://{host}:{wss_port}/sub`
//! 建连 → 发认证包（op=7）→ 每 30s 心跳（op=2）→ 收弹幕（op=5）。
//!
//! 弹幕包二进制格式（大端）：
//! ```text
//! 0..4    packet_len  整包长度（含 16 字节头）
//! 4..6    header_len  头长度（固定 16）
//! 6..8    protover    0=JSON / 1=认证心跳 / 2=zlib / 3=brotli
//! 8..12   operation   2=心跳 3=心跳回 5=弹幕 7=认证 8=认证回
//! 12..16  sequence    序列号（固定 1）
//! 16..     body
//! ```
//! 压缩包（protover 2/3）解压后仍是完整包序列，需二次拆包。

use std::time::{Duration, Instant};

use flate2::read::ZlibDecoder;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::protocol::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::live::LiveClient;
use crate::{BpiClient, BpiError, BpiResult};

type WsStream = WebSocketStream<MaybeTlsStream<TcpStream>>;

// ===================== 包协议常量 =====================

const HEADER_LEN: usize = 16;
/// 心跳 / 认证回包
const OP_HEARTBEAT: u32 = 2;
/// 心跳回包（body 4 字节人气）
const OP_HEARTBEAT_REPLY: u32 = 3;
/// 弹幕消息
const OP_MESSAGE: u32 = 5;
/// 认证请求
const OP_AUTH: u32 = 7;
/// 认证回包
const OP_AUTH_REPLY: u32 = 8;
/// 未压缩 JSON
const VER_NORMAL: u16 = 0;
/// 认证 / 心跳
const VER_AUTH: u16 = 1;
/// zlib 压缩
const VER_ZLIB: u16 = 2;
/// brotli 压缩
const VER_BROTLI: u16 = 3;
/// 心跳间隔（B 站要求 30s 内一次）
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(28);

// ===================== 消息模型 =====================

/// 普通弹幕（DANMU_MSG）
#[derive(Debug, Clone, PartialEq)]
pub struct LiveDanmaku {
    pub uid: i64,
    pub uname: String,
    pub text: String,
    /// 弹幕时间戳（`info[0][4]`，Unix 毫秒）
    pub timestamp: i64,
    /// 十进制颜色值（默认 0xFFFFFF 白色）
    pub color: u32,
}

/// 直播间实时消息（弹幕 / 人气 / 其他互动消息）
#[derive(Debug, Clone, PartialEq)]
pub enum LiveMessage {
    /// 普通弹幕
    Danmaku(LiveDanmaku),
    /// 在线人数（心跳回包）
    OnlineCount(u32),
    /// 礼物/SC/进场等其他 cmd（保留原始 cmd 供上层扩展）
    Cmd { cmd: String, data: Value },
}

// ===================== 连接 =====================

/// 直播间弹幕 WebSocket 连接。建立后调用方异步 `recv()` 消费消息流；
/// 断开（主播下播/网络中断）时 `recv()` 返回 `None`，上层负责重连。
pub struct LiveMessageStream {
    room_id: u64,
    ws: WsStream,
    /// 心跳定时器（select 中驱动）
    heartbeat: tokio::time::Interval,
    /// 跨 WS 消息的字节缓冲（TCP 分片/多包合并）
    buf: Vec<u8>,
}

impl LiveMessageStream {
    /// 建立直播间弹幕连接（ensure_buvid → danmu_info → WS → AUTH，等待认证通过）。
    pub async fn connect(client: &BpiClient, room_id: u64) -> BpiResult<Self> {
        // buvid 必须在取 token 之前就位：认证包的 `buvid` 用它，服务端对伪造值
        // 直接 close 1006。游客客户端没有 Account，只能靠 spi 补出的 jar cookie。
        client.ensure_buvid_cookies().await?;

        let info = client.live().danmu_info(room_id, 0).await?;
        if info.host_list.is_empty() {
            return Err(BpiError::network("live danmu info returned no host"));
        }

        // host_list 是**候选**列表：首个接入点可能已下线或握手失败（实测会出现
        // closed / 1006），必须逐个回退，而不是只试第一个就整体失败。
        let mut ws = None;
        let mut last_err = String::new();
        for host in &info.host_list {
            let url = format!("wss://{}:{}/sub", host.host, host.wss_port);
            match connect_async(&url).await {
                Ok((socket, _response)) => {
                    ws = Some(socket);
                    break;
                }
                Err(e) => {
                    tracing::debug!(host = %url, "弹幕 WS 接入点不可用，尝试下一个");
                    last_err = format!("{url}: {e}");
                }
            }
        }
        let mut ws = ws.ok_or_else(|| {
            BpiError::network(format!(
                "danmaku ws connect: {} 个接入点均失败，最后一个: {last_err}",
                info.host_list.len()
            ))
        })?;

        // 认证包：protover=3（brotli 压缩接收），platform=web
        //
        // buvid 必须是**真实** buvid3：上游实测伪造 buvid 的游客连接会被
        // close 1006 直接拒掉。真实值此前已经可达（`danmu_info` 内部触发 WBI
        // 签名 → `ensure_buvid_cookies` 已把 spi 的 b_3 种进 jar），这里过去却
        // 只看 `get_account()`，游客永远拿不到 Account，于是走了伪造分支。
        let account = client.get_account();
        let uid = account
            .as_ref()
            .and_then(|a| a.dede_user_id.parse::<i64>().ok())
            .unwrap_or(0);
        let buvid = client.buvid3().ok_or_else(|| {
            BpiError::missing_prerequisite(
                "弹幕 WS 需要真实 buvid3：先调用 BpiClient::ensure_buvid_cookies()，或注入含 buvid3 的 cookie",
            )
        })?;
        let auth_body = serde_json::json!({
            "uid": uid,
            "roomid": room_id,
            "protover": 3,
            "buvid": buvid,
            "platform": "web",
            "type": 2,
            "key": info.token,
        });
        let auth_packet = encode_packet(auth_body.to_string().as_bytes(), VER_AUTH, OP_AUTH);
        ws.send(Message::Binary(auth_packet))
            .await
            .map_err(|e| BpiError::network(format!("danmaku auth send: {e}")))?;

        // 等待认证通过：读到 op=8（认证回包）即成功；心跳回包/首条弹幕
        // 也能证明链路已通（服务端只在认证后回包）。期间忽略其它数据。
        let mut buf = Vec::new();
        let auth_deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let remaining = auth_deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(BpiError::network("danmaku auth timed out"));
            }
            let msg = tokio::time::timeout(remaining, ws.next())
                .await
                .map_err(|_| BpiError::network("danmaku auth timed out"))?
                .ok_or_else(|| BpiError::network("danmaku ws closed during auth"))?;
            match msg {
                Ok(Message::Binary(bytes)) => {
                    buf.extend_from_slice(&bytes);
                    let mut msgs = Vec::new();
                    process_buffer(&mut buf, &mut msgs);
                    if msgs.iter().any(is_auth_confirmed) {
                        break;
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    return Err(BpiError::network(format!(
                        "danmaku ws error during auth: {e}"
                    )));
                }
            }
        }

        Ok(Self {
            room_id,
            ws,
            heartbeat: tokio::time::interval_at(
                tokio::time::Instant::now() + HEARTBEAT_INTERVAL,
                HEARTBEAT_INTERVAL,
            ),
            buf: Vec::new(),
        })
    }

    /// 直播间 ID
    pub fn room_id(&self) -> u64 {
        self.room_id
    }

    /// 读取下一条弹幕消息。连接断开返回 `None`（上层重连）。
    pub async fn recv(&mut self) -> Option<LiveMessage> {
        loop {
            tokio::select! {
                _ = self.heartbeat.tick() => {
                    let pkt = encode_packet(&[], VER_AUTH, OP_HEARTBEAT);
                    if self.ws.send(Message::Binary(pkt)).await.is_err() {
                        return None;
                    }
                }
                msg = self.ws.next() => {
                    match msg? {
                        Ok(Message::Binary(bytes)) => {
                            self.buf.extend_from_slice(&bytes);
                            let mut msgs = Vec::new();
                            process_buffer(&mut self.buf, &mut msgs);
                            if let Some(m) = msgs.into_iter().next() {
                                return Some(m);
                            }
                        }
                        Ok(Message::Close(_)) | Err(_) => return None,
                        Ok(_) => {}
                    }
                }
            }
        }
    }

    /// 关闭连接（停止心跳）。
    pub async fn close(mut self) {
        let _ = self.ws.close(None).await;
    }
}

// ===================== 包编解码 =====================

fn encode_packet(body: &[u8], ver: u16, op: u32) -> Vec<u8> {
    let len = HEADER_LEN + body.len();
    let mut out = Vec::with_capacity(len);
    out.extend_from_slice(&(len as u32).to_be_bytes());
    out.extend_from_slice(&(HEADER_LEN as u16).to_be_bytes());
    out.extend_from_slice(&ver.to_be_bytes());
    out.extend_from_slice(&op.to_be_bytes());
    out.extend_from_slice(&1u32.to_be_bytes()); // sequence
    out.extend_from_slice(body);
    out
}

/// 从缓冲解出完整包；剩余不完整字节留在缓冲（等待下个 WS 消息补齐）。
fn process_buffer(buf: &mut Vec<u8>, out: &mut Vec<LiveMessage>) {
    let mut pos = 0usize;
    while pos + HEADER_LEN <= buf.len() {
        let len = u32::from_be_bytes(buf[pos..pos + 4].try_into().expect("4 bytes")) as usize;
        if len < HEADER_LEN || pos + len > buf.len() {
            break;
        }
        let header_len =
            u16::from_be_bytes(buf[pos + 4..pos + 6].try_into().expect("2 bytes")) as usize;
        let ver = u16::from_be_bytes(buf[pos + 6..pos + 8].try_into().expect("2 bytes"));
        let op = u32::from_be_bytes(buf[pos + 8..pos + 12].try_into().expect("4 bytes"));
        let body = buf[pos + header_len..pos + len].to_vec();
        handle_packet(ver, op, &body, out);
        pos += len;
    }
    if pos > 0 {
        buf.drain(..pos);
    }
}

fn handle_packet(ver: u16, op: u32, body: &[u8], out: &mut Vec<LiveMessage>) {
    match op {
        OP_MESSAGE => match ver {
            VER_NORMAL => push_cmd(body, out),
            VER_ZLIB => {
                if let Ok(decoded) = zlib_decompress(body) {
                    for inner in extract_packets(&decoded) {
                        handle_packet(inner.ver, inner.op, &inner.body, out);
                    }
                }
            }
            VER_BROTLI => {
                if let Ok(decoded) = brotli_decompress(body) {
                    for inner in extract_packets(&decoded) {
                        handle_packet(inner.ver, inner.op, &inner.body, out);
                    }
                }
            }
            _ => {}
        },
        OP_HEARTBEAT_REPLY => {
            let online = if body.len() >= 4 {
                u32::from_be_bytes(body[..4].try_into().expect("4 bytes"))
            } else {
                0
            };
            out.push(LiveMessage::OnlineCount(online));
        }
        OP_AUTH_REPLY => {
            // 认证回包（`{code:0}` 表示认证成功）。转为 Cmd 供 connect 的
            // 认证确认逻辑检测；recv() 阶段已过，不会流到上层。
            let data = serde_json::from_slice::<Value>(body).unwrap_or(Value::Null);
            out.push(LiveMessage::Cmd {
                cmd: "AUTH_REPLY".to_string(),
                data,
            });
        }
        _ => {}
    }
}

fn extract_packets(data: &[u8]) -> Vec<InnerPacket> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos + HEADER_LEN <= data.len() {
        let len = u32::from_be_bytes(data[pos..pos + 4].try_into().expect("4 bytes")) as usize;
        if len < HEADER_LEN || pos + len > data.len() {
            break;
        }
        let header_len =
            u16::from_be_bytes(data[pos + 4..pos + 6].try_into().expect("2 bytes")) as usize;
        let ver = u16::from_be_bytes(data[pos + 6..pos + 8].try_into().expect("2 bytes"));
        let op = u32::from_be_bytes(data[pos + 8..pos + 12].try_into().expect("4 bytes"));
        out.push(InnerPacket {
            ver,
            op,
            body: data[pos + header_len..pos + len].to_vec(),
        });
        pos += len;
    }
    out
}

struct InnerPacket {
    ver: u16,
    op: u32,
    body: Vec<u8>,
}

/// 把一个内层包 body 拆成若干条消息写入 `out`。
///
/// **为什么不能整块 `from_slice`**：一个 op5 内层包可以携带**多条** JSON，用
/// `0x00`~`0x1f` 的控制符（上游多用 `0x1f`）拼接。上游解析逻辑是
/// `body.split(/[\x00-\x1f]+/)` 后逐条 `try parse`。整块解析会因为 trailing data
/// 直接失败——而原先的实现是 `else { return }`，**整帧消息被静默丢弃**，调用方
/// 只看到"弹幕偶尔少几条"，且没有任何错误可查。实测 `DANMU_MSG`、
/// `INTERACT_WORD_V2`、`ONLINE_RANK_COUNT` 经常同帧出现。
///
/// 按控制符切分是安全的：RFC 8259 规定 JSON 文本里未转义的控制字符本身就是非法
/// 字符，合法 JSON 内部的控制符只可能以 `\u00XX` 六字符转义形式存在，不受切分影响。
fn push_cmd(body: &[u8], out: &mut Vec<LiveMessage>) {
    for part in body.split(|b| *b <= 0x1f) {
        push_one_json(part, out);
    }
}

/// 解析单条 JSON 并分发；解析失败或非对象则跳过（不牵连同批其它消息）。
fn push_one_json(part: &[u8], out: &mut Vec<LiveMessage>) {
    let Ok(value) = serde_json::from_slice::<Value>(part) else {
        return;
    };
    if !value.is_object() {
        return;
    }
    let Some(cmd) = value.get("cmd").and_then(|c| c.as_str()) else {
        return;
    };
    if cmd.starts_with("DANMU_MSG") {
        let Some(info) = value.get("info").and_then(|i| i.as_array()) else {
            out.push(LiveMessage::Cmd {
                cmd: cmd.to_string(),
                data: value,
            });
            return;
        };
        let text = info
            .get(1)
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        let user = info.get(2).and_then(|u| u.as_array());
        let uid = user
            .and_then(|u| u.first())
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let uname = user
            .and_then(|u| u.get(1))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let meta = info.first().and_then(|m| m.as_array());
        let timestamp = meta
            .and_then(|m| m.get(4))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let color = meta
            .and_then(|m| m.get(3))
            .and_then(|v| v.as_i64())
            .unwrap_or(0xFFFFFF) as u32;
        out.push(LiveMessage::Danmaku(LiveDanmaku {
            uid,
            uname,
            text,
            timestamp,
            color,
        }));
    } else {
        out.push(LiveMessage::Cmd {
            cmd: cmd.to_string(),
            data: value,
        });
    }
}

// ===================== 解压 =====================

fn zlib_decompress(data: &[u8]) -> Result<Vec<u8>, BpiError> {
    use std::io::Read;
    let mut decoder = ZlibDecoder::new(data);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|e| BpiError::parse(format!("danmaku zlib decompress: {e}")))?;
    Ok(out)
}

fn brotli_decompress(data: &[u8]) -> Result<Vec<u8>, BpiError> {
    use std::io::Read;
    let mut decoder = brotli::Decompressor::new(data, 4096);
    let mut out = Vec::new();
    decoder
        .read_to_end(&mut out)
        .map_err(|e| BpiError::parse(format!("danmaku brotli decompress: {e}")))?;
    Ok(out)
}

/// 该消息是否可视为「认证已通过」。
///
/// 认证回包必须**校验 `code`**：上游用 `0` 表示成功、`-101` 表示 token 无效。
/// 不校验时，`getDanmuInfo` 返回空 token 这一已知失败模式会被判成"认证通过"，
/// `connect()` 照常返回 `Ok`，失败被完全吞掉。
fn is_auth_confirmed(m: &LiveMessage) -> bool {
    match m {
        LiveMessage::Cmd { cmd, data } => {
            let is_auth_reply = cmd == "AUTH_REPLY" || cmd == "AUTH_SUCCESS";
            if !is_auth_reply {
                return false;
            }
            match data.get("code").and_then(Value::as_i64) {
                Some(0) | None => true,
                Some(code) => {
                    tracing::warn!(code, "弹幕 WS 认证被拒绝");
                    false
                }
            }
        }
        // 心跳回包 / 首条弹幕只会在认证通过后被服务端下发，同样证明链路已通。
        LiveMessage::Danmaku(_) | LiveMessage::OnlineCount(_) => true,
    }
}

impl<'a> LiveClient<'a> {
    /// 建立直播间实时弹幕连接（`message_stream`）。
    ///
    /// 返回后由调用方 `recv()` 消费；断开返回 `None`，上层决定重连。
    pub async fn message_stream(&self, room_id: u64) -> BpiResult<LiveMessageStream> {
        LiveMessageStream::connect(self.client, room_id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_roundtrip() {
        let body = b"hello";
        let pkt = encode_packet(body, VER_AUTH, OP_HEARTBEAT);
        assert_eq!(pkt.len(), HEADER_LEN + body.len());
        let mut buf = pkt.clone();
        let mut out = Vec::new();
        process_buffer(&mut buf, &mut out);
        assert!(buf.is_empty());
        assert!(out.is_empty()); // 心跳 op 不产出消息，仅验证拆包不报错
        assert_eq!(
            u32::from_be_bytes(pkt[8..12].try_into().unwrap()),
            OP_HEARTBEAT
        );
    }

    #[test]
    fn partial_packet_stays_buffered() {
        let pkt = encode_packet(b"x", VER_NORMAL, OP_MESSAGE);
        let mut buf = pkt[..HEADER_LEN - 2].to_vec(); // 截断
        let mut out = Vec::new();
        process_buffer(&mut buf, &mut out);
        assert_eq!(buf.len(), HEADER_LEN - 2); // 未消费
        buf.extend_from_slice(&pkt[HEADER_LEN - 2..]);
        process_buffer(&mut buf, &mut out);
        assert!(buf.is_empty());
    }

    #[test]
    fn parse_danmu_msg() {
        let json = serde_json::json!({
            "cmd": "DANMU_MSG",
            "info": [
                [0, 1, 25, 16711680, 1700000000, 0],
                "你好，B站",
                [123, "Alice", 0, 0, 0],
            ],
        });
        let mut out = Vec::new();
        push_cmd(&serde_json::to_vec(&json).unwrap(), &mut out);
        assert_eq!(out.len(), 1);
        match &out[0] {
            LiveMessage::Danmaku(d) => {
                assert_eq!(d.uid, 123);
                assert_eq!(d.uname, "Alice");
                assert_eq!(d.text, "你好，B站");
                assert_eq!(d.timestamp, 1700000000);
                assert_eq!(d.color, 16711680);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn parse_auth_reply_confirms_auth() {
        let pkt = encode_packet(br#"{"code":0}"#, VER_AUTH, OP_AUTH_REPLY);
        let mut buf = pkt;
        let mut out = Vec::new();
        process_buffer(&mut buf, &mut out);
        assert_eq!(out.len(), 1);
        match &out[0] {
            LiveMessage::Cmd { cmd, data } => {
                assert_eq!(cmd, "AUTH_REPLY");
                assert_eq!(data.get("code"), Some(&serde_json::json!(0)));
            }
            other => panic!("unexpected: {other:?}"),
        }
        assert!(is_auth_confirmed(&out[0]));
    }

    /// 一个 op5 内层包的 body 可能是**多条 JSON 用控制符（`\x00`~`\x1f`）拼接**。
    ///
    /// 上游在 `DANMU_MSG` + `INTERACT_WORD_V2` + `ONLINE_RANK_COUNT` 同帧的高频
    /// 房间里会这么发。用 `from_slice` 解析整块会因为 trailing data 失败，
    /// 导致**整帧消息被静默丢弃**——调用方只看到"弹幕偶尔少几条"，无从排查。
    #[test]
    fn batched_body_splits_into_every_json_message() {
        let danmu = r#"{"cmd":"DANMU_MSG","info":[[0,1,25,16711680,1700000000,0],"第一条",[123,"Alice",0,0,0]]}"#;
        let rank = br#"{"cmd":"ONLINE_RANK_COUNT","data":{"count":1}}"#;
        let guard = br#"{"cmd":"INTERACT_WORD_V2","data":{"pb":"base64=="}}"#;
        let mut body = Vec::new();
        body.extend_from_slice(danmu.as_bytes());
        body.push(0x1f);
        body.extend_from_slice(rank);
        body.push(0x00);
        body.extend_from_slice(guard);

        let mut out = Vec::new();
        push_cmd(&body, &mut out);

        assert_eq!(
            out.len(),
            3,
            "三条 JSON 应全部解出，实际只解出 {} 条",
            out.len()
        );
        assert!(matches!(&out[0], LiveMessage::Danmaku(d) if d.text == "第一条"));
        assert!(matches!(&out[1], LiveMessage::Cmd { cmd, .. } if cmd == "ONLINE_RANK_COUNT"));
        assert!(matches!(&out[2], LiveMessage::Cmd { cmd, .. } if cmd == "INTERACT_WORD_V2"));
    }

    /// 分隔符之外还可能夹着无法解析的碎片（上游的分隔符不保证干净）。
    /// 碎片必须被跳过而不是让整帧失败——这是"逐条 try parse"而非"整块 parse"
    /// 的直接收益。
    #[test]
    fn unparsable_fragments_are_skipped_not_fatal() {
        let mut body = Vec::new();
        body.extend_from_slice(b"\x1f\x1fgarbage\x1f");
        body.extend_from_slice(br#"{"cmd":"WATCHED_CHANGE","data":{"num":9}}"#);
        body.extend_from_slice(b"\x00\x1f");

        let mut out = Vec::new();
        push_cmd(&body, &mut out);

        assert_eq!(out.len(), 1);
        assert!(matches!(&out[0], LiveMessage::Cmd { cmd, .. } if cmd == "WATCHED_CHANGE"));
    }

    /// 认证回包 `code != 0`（上游用 `-101` 表示 token 无效）必须能被识别为失败。
    ///
    /// 不校验 `code` 时，`getDanmuInfo` 返回空 token 这种已知失败模式会被当成
    /// "认证成功"，错误被完全吞掉。
    #[test]
    fn auth_reply_with_error_code_is_not_confirmed() {
        let pkt = encode_packet(br#"{"code":-101}"#, VER_AUTH, OP_AUTH_REPLY);
        let mut buf = pkt;
        let mut out = Vec::new();
        process_buffer(&mut buf, &mut out);

        assert_eq!(out.len(), 1);
        assert!(
            !is_auth_confirmed(&out[0]),
            "code=-101 的认证回包不应算认证通过"
        );
    }

    /// 真实连接集成测试：连接一个直播间弹幕 WS，验证 TLS 握手 + AUTH 认证 +
    /// 能收到消息。`#[ignore]` 手动运行（`cargo test -- --ignored`）。
    #[ignore]
    #[tokio::test]
    async fn real_connect() {
        let client = crate::BpiClient::builder().build().expect("client build");
        let room_id = 25016488; // 长期直播的公共直播间
        let mut stream = client
            .live()
            .message_stream(room_id)
            .await
            .expect("connect + auth");
        // 5 秒内应能收到弹幕/人气/其他 cmd（认证通过后链路即通）；
        // 期间消息间隔可能超过 deadline，超时视为本次采集结束而非失败。
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut got = 0;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let Some(msg) = tokio::time::timeout(remaining, stream.recv())
                .await
                .ok()
                .flatten()
            else {
                break; // 超时或连接断开：结束采集
            };
            println!("[real_connect] msg: {msg:?}");
            got += 1;
            if got >= 5 {
                break;
            }
        }
        assert!(got > 0, "房间 {room_id} 5 秒内未收到任何弹幕消息");
    }
}
