//! 服务器时间校准。
//!
//! `x/click-interface/click/now` 返回 B 站服务器的秒级时间戳。签名（尤其 WBI 的
//! `wts`）、"刚刚/几分钟前"这类相对时间、直播心跳节拍都依赖本地时钟——一旦设备
//! 时间漂移，表现是**莫名其妙的 -352 风控**或时间字段全错。这个接口让调用方能
//! 拿到基准值自行纠正。
//!
//! 字段取自 2026-09-27 匿名实测响应。

use serde::{Deserialize, Serialize};

use crate::misc::MiscClient;
use crate::{BilibiliRequest, BpiResult};

const CLICK_NOW_ENDPOINT: &str = "https://api.bilibili.com/x/click-interface/click/now";

/// 服务器当前时间（秒）。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiscServerTime {
    /// 服务器 Unix 秒级时间戳。
    #[serde(default)]
    pub now: i64,
}

impl MiscServerTime {
    /// 本地时钟与服务器时钟的偏差（秒）。
    ///
    /// 正值表示本地慢于服务器。调用方据此修正本地时间：
    /// `offset = now - local_now`。
    pub fn offset_seconds(&self, local_now: i64) -> i64 {
        self.now - local_now
    }
}

impl MiscClient<'_> {
    /// 取 B 站服务器当前时间（秒级时间戳）。
    pub async fn server_time(&self) -> BpiResult<MiscServerTime> {
        self.client
            .get(CLICK_NOW_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("misc.server_time")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const BODY: &str = r#"{"code":0,"message":"0","ttl":1,"data":{"now":1790499717}}"#;

    #[test]
    fn server_time_decodes_and_computes_offset() -> BpiResult<()> {
        let payload = ApiEnvelope::<MiscServerTime>::from_slice(BODY.as_bytes())?.into_payload()?;

        assert_eq!(payload.now, 1_790_499_717);
        // 本地慢 5 秒
        assert_eq!(payload.offset_seconds(1_790_499_712), 5);
        // 本地快 3 秒 → 负偏移
        assert_eq!(payload.offset_seconds(1_790_499_720), -3);
        Ok(())
    }
}
