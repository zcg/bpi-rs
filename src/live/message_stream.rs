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

/// 弹幕携带的粉丝勋章（`info[3]`）。
///
/// 空勋章上游给的是**空数组**，此时整体为 `None`。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveDanmakuMedal {
    /// 勋章等级。
    pub level: i64,
    /// 勋章名（"粉丝牌名"）。
    pub name: String,
    /// 主播名。
    pub anchor_name: String,
    /// 主播房间号。
    pub room_id: i64,
    /// 勋章颜色。
    pub color: i64,
    /// 守护等级（`info[3][8]`，非大航海为 0）。
    pub guard_level: i64,
}

/// 弹幕携带的用户等级信息（`info[4]`）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveDanmakuUserLevel {
    /// UL 等级。
    pub level: i64,
    /// 等级颜色。
    pub color: i64,
    /// 等级排名文案（形如 `">50000"`；未上榜时为空串）。
    pub rank_text: String,
}

/// 弹幕携带的头衔（`info[5]`）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveDanmakuTitle {
    /// 头衔名。
    pub name: String,
    /// 头衔图标。
    pub icon: String,
}

/// 普通弹幕（`DANMU_MSG`）。
///
/// 字段索引取自 `info` 数组（实测长度 18）。⚠️ **数组位含义随版本微调**，所有取值
/// 都做了长度与类型保护，绝不硬索引越界；需要未建模的位时用 [`Self::raw`]。
#[derive(Debug, Clone, PartialEq)]
pub struct LiveDanmaku {
    /// 发送者 uid（`info[2][0]`）。
    pub uid: i64,
    /// 发送者昵称（`info[2][1]`）。
    pub uname: String,
    /// 弹幕文本（`info[1]`）。
    pub text: String,
    /// 弹幕时间戳（`info[0][4]`，毫秒）。
    pub timestamp: i64,
    /// 弹幕颜色（`info[0][3]`，十进制；缺省白色）。
    pub color: u32,
    /// 渐变色（`info[0][11]`）；实测形如 `[起始色, 结束色]`，无渐变时为空。
    pub gradient_color: Vec<i64>,
    /// 弹幕类型（`info[0][9]`；0 = 普通，1/4/5 等对应不同气泡样式）。
    pub danmaku_type: i64,
    /// 是否房管（`info[2][2]`，实测为 int 0/1）。
    pub is_admin: i64,
    /// 是否 VIP（`info[2][3]`）。
    pub is_vip: i64,
    /// 是否年费 VIP（`info[2][4]`）。
    pub is_year_vip: i64,
    /// 发送者等级（`info[2][5]`）。
    pub user_rank: i64,
    /// 昵称颜色（`info[2][7]`，形如 `#RRGGBB`；部分场景为十进制色值）。
    pub name_color: String,
    /// 粉丝勋章（`info[3]`）；无勋章时为 `None`。
    pub medal: Option<LiveDanmakuMedal>,
    /// 用户等级（`info[4]`）。
    pub user_level: Option<LiveDanmakuUserLevel>,
    /// 头衔（`info[5]`）；无头衔时为 `None`。
    pub title: Option<LiveDanmakuTitle>,
    /// 守护/大航海等级（`info[7]`）。
    pub guard_level: i64,
    /// 校验与时间戳（`info[9].ts`）；上游用 `ct` 校验消息未被篡改。
    pub check_timestamp: i64,
    /// 扩展信息（`info[15]`），内含旧协议的 `extra` JSON 串与 `user` 信息。
    pub extra: Option<Value>,
    /// 原始 `info` 数组。
    ///
    /// 保留它是因为索引含义会随上游版本变动：新增字段时不必等 SDK 跟进，调用方可
    /// 直接从 `raw` 里取。代价是每条弹幕多留一份数组，对高频房间可忽略。
    pub raw: Vec<Value>,
}

/// 直播间实时消息（弹幕 / 人气 / 其他互动消息）
///
/// `Danmaku` 用 `Box` 包裹：补全字段后单条弹幕结构体明显大于其它变体，不装箱时
/// 整个枚举都按最大变体占内存，每条消息都要付这个代价。
#[derive(Debug, Clone, PartialEq)]
pub enum LiveMessage {
    /// 普通弹幕
    Danmaku(Box<LiveDanmaku>),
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
        out.push(LiveMessage::Danmaku(Box::new(parse_danmu(info))));
    } else {
        out.push(LiveMessage::Cmd {
            cmd: cmd.to_string(),
            data: value,
        });
    }
}

/// 取数组第 `index` 个元素（越界返回 None）。
///
/// `info` 的长度与位含义随上游版本变动，这里所有访问都经它兜底，绝不硬索引。
fn at(arr: &[Value], index: usize) -> Option<&Value> {
    arr.get(index)
}

/// 取数组元素的整数值（类型不符时用 `default`）。
fn int_at(arr: &[Value], index: usize, default: i64) -> i64 {
    arr.get(index).and_then(Value::as_i64).unwrap_or(default)
}

/// 取数组元素的字符串（类型不符时用空串）。
fn str_at(arr: &[Value], index: usize) -> String {
    arr.get(index)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// 解析 `DANMU_MSG.info`。
///
/// 索引含义见 [`LiveDanmaku`] 的字段注释。全部访问都经 `at`/`int_at`/`str_at`
/// 做长度与类型保护：上游缩短数组或改字段类型时只会丢字段，不会 panic。
fn parse_danmu(info: &[Value]) -> LiveDanmaku {
    let meta = at(info, 0).and_then(Value::as_array);
    let user = at(info, 2).and_then(Value::as_array);
    let medal_arr = at(info, 3).and_then(Value::as_array);
    let level_arr = at(info, 4).and_then(Value::as_array);
    let title_arr = at(info, 5).and_then(Value::as_array);

    LiveDanmaku {
        uid: user.map(|u| int_at(u, 0, 0)).unwrap_or(0),
        uname: user.map(|u| str_at(u, 1)).unwrap_or_default(),
        text: str_at(info, 1),
        timestamp: meta.map(|m| int_at(m, 4, 0)).unwrap_or(0),
        color: meta.map(|m| int_at(m, 3, 0xFFFFFF)).unwrap_or(0xFFFFFF) as u32,
        gradient_color: meta
            .and_then(|m| at(m, 11))
            .and_then(Value::as_array)
            .map(|colors| colors.iter().filter_map(Value::as_i64).collect())
            .unwrap_or_default(),
        danmaku_type: meta.map(|m| int_at(m, 9, 0)).unwrap_or(0),
        is_admin: user.map(|u| int_at(u, 2, 0)).unwrap_or(0),
        is_vip: user.map(|u| int_at(u, 3, 0)).unwrap_or(0),
        is_year_vip: user.map(|u| int_at(u, 4, 0)).unwrap_or(0),
        user_rank: user.map(|u| int_at(u, 5, 0)).unwrap_or(0),
        name_color: user.map(|u| str_at(u, 7)).unwrap_or_default(),
        medal: medal_arr
            .filter(|m| !m.is_empty())
            .map(|m| LiveDanmakuMedal {
                level: int_at(m, 0, 0),
                name: str_at(m, 1),
                anchor_name: str_at(m, 2),
                room_id: int_at(m, 3, 0),
                color: int_at(m, 4, 0),
                guard_level: int_at(m, 8, 0),
            }),
        user_level: level_arr
            .filter(|l| !l.is_empty())
            .map(|l| LiveDanmakuUserLevel {
                level: int_at(l, 0, 0),
                color: int_at(l, 2, 0),
                rank_text: str_at(l, 3),
            }),
        title: title_arr
            .filter(|t| !t.is_empty())
            .map(|t| LiveDanmakuTitle {
                name: str_at(t, 0),
                icon: str_at(t, 1),
            }),
        guard_level: int_at(info, 7, 0),
        check_timestamp: at(info, 9)
            .and_then(Value::as_object)
            .and_then(|o| o.get("ts"))
            .and_then(Value::as_i64)
            .unwrap_or(0),
        extra: at(info, 15).cloned(),
        raw: info.to_vec(),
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

    /// 完整 `info`（实测长度 18）必须把常用字段全部解出。
    ///
    /// 取值索引依据：`info[0][3]=颜色 [0][4]=时间戳 [0][9]=弹幕类型 [0][11]=渐变色`、
    /// `info[2]=[uid,uname,房管,VIP,年费VIP,等级,?,昵称色]`、
    /// `info[3]=勋章`、`info[4]=用户等级`、`info[5]=头衔`、`info[7]=守护等级`、
    /// `info[9]={ct,ts}`、`info[15]=扩展`。
    #[test]
    fn parse_danmu_msg_extracts_full_field_set() {
        let json = serde_json::json!({
            "cmd": "DANMU_MSG:4:0:2:2:2:0",
            "info": [
                [0, 1, 25, 16711680, 1700000000, 0, 0, 0, 0, 5, 0, [11228682, 16777215], 0],
                "完整字段",
                [123, "Alice", 1, 1, 1, 22, 1, "#FF6699"],
                [21, "小星星", "主播名", 5050, 61426, 1, "", 0, 3],
                [20, 0, 6406234, ">50000", 12345],
                ["老爷", "https://i0.hdslb.com/title.png"],
                0, 3, 0,
                { "ct": "abc", "ts": 1700000001 },
                0, 0, 0, 0, 0,
                { "extra": "{}", "user": { "base": "x" } },
                0, 0,
            ],
        });
        let mut out = Vec::new();
        push_cmd(&serde_json::to_vec(&json).unwrap(), &mut out);

        let LiveMessage::Danmaku(d) = &out[0] else {
            panic!("expected danmaku, got {:?}", out[0]);
        };

        assert_eq!(d.text, "完整字段");
        assert_eq!(d.danmaku_type, 5);
        assert_eq!(d.gradient_color, vec![11228682, 16777215]);
        assert_eq!(d.is_admin, 1);
        assert_eq!(d.is_vip, 1);
        assert_eq!(d.is_year_vip, 1);
        assert_eq!(d.user_rank, 22);
        assert_eq!(d.name_color, "#FF6699");
        assert_eq!(d.guard_level, 3);
        assert_eq!(d.check_timestamp, 1700000001);

        let medal = d.medal.as_ref().expect("应解出勋章");
        assert_eq!(medal.level, 21);
        assert_eq!(medal.name, "小星星");
        assert_eq!(medal.anchor_name, "主播名");
        assert_eq!(medal.room_id, 5050);
        assert_eq!(medal.guard_level, 3);

        let level = d.user_level.as_ref().expect("应解出用户等级");
        assert_eq!(level.level, 20);
        assert_eq!(level.rank_text, ">50000");

        let title = d.title.as_ref().expect("应解出头衔");
        assert_eq!(title.name, "老爷");

        assert!(d.extra.is_some(), "应保留 info[15] 扩展信息");
        assert_eq!(d.raw.len(), 18, "raw 应保留完整 info");
    }

    /// 上游把数组缩短或改了字段类型时，只丢字段、不 panic。
    #[test]
    fn parse_danmu_msg_survives_short_or_mistyped_info() {
        for info in [
            // 只有两个元素
            serde_json::json!([[], "短"]),
            // 类型错乱：数字当数组、字符串当对象
            serde_json::json!([0, "文本", 5, "不是数组", {"ts": "不是数字"}, 15]),
            // 空数组
            serde_json::json!([]),
        ] {
            let json = serde_json::json!({ "cmd": "DANMU_MSG", "info": info });
            let mut out = Vec::new();
            push_cmd(&serde_json::to_vec(&json).unwrap(), &mut out);

            assert_eq!(out.len(), 1, "仍应产出一条弹幕");
            let LiveMessage::Danmaku(d) = &out[0] else {
                panic!("expected danmaku");
            };
            // 降级后字段取默认值，且勋章/等级/头衔不应凭空造出来
            assert_eq!(d.uid, 0);
            assert!(d.medal.is_none() || d.raw.len() >= 3);
        }
    }

    /// 无勋章时（`info[3]` 为空数组）应是 `None` 而不是空结构。
    #[test]
    fn parse_danmu_msg_empty_medal_becomes_none() {
        let json = serde_json::json!({
            "cmd": "DANMU_MSG",
            "info": [[0, 0, 0, 0, 1, 0], "无勋章", [1, "u", 0, 0, 0], [], [], []],
        });
        let mut out = Vec::new();
        push_cmd(&serde_json::to_vec(&json).unwrap(), &mut out);

        let LiveMessage::Danmaku(d) = &out[0] else {
            panic!("expected danmaku");
        };
        assert!(d.medal.is_none());
        assert!(d.user_level.is_none());
        assert!(d.title.is_none());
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
