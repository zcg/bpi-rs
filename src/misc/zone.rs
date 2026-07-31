//! 地理位置与全站广播服务器查询接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/misc)

use serde::{Deserialize, Serialize};

use crate::misc::MiscClient;
use crate::{BilibiliRequest, BpiResult};

const ZONE_ENDPOINT: &str = "https://api.bilibili.com/x/web-interface/zone";
const LIVE_IP_INFO_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-room/v1/index/getIpInfo";
const BROADCAST_SERVERS_ENDPOINT: &str =
    "https://api.bilibili.com/x/web-interface/broadcast/servers";

/// `/x/web-interface/zone` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiscZoneInfo {
    /// 请求方 IP。
    #[serde(default)]
    pub addr: String,
    /// 国家或地区。
    #[serde(default)]
    pub country: String,
    /// 省份。
    #[serde(default)]
    pub province: String,
    /// 城市。
    #[serde(default)]
    pub city: String,
    /// 运营商。
    #[serde(default)]
    pub isp: String,
    /// 经度。
    #[serde(default)]
    pub longitude: f64,
    /// 纬度。
    #[serde(default)]
    pub latitude: f64,
    /// 地区代码。
    #[serde(default)]
    pub zone_id: i64,
    /// 国家代码。
    #[serde(default)]
    pub country_code: i64,
}

/// `/xlive/web-room/v1/index/getIpInfo` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiscLiveIpInfo {
    /// 请求方 IP。
    #[serde(default)]
    pub addr: String,
    /// 国家或地区。
    #[serde(default)]
    pub country: String,
    /// 省份。
    #[serde(default)]
    pub province: String,
    /// 城市。
    #[serde(default)]
    pub city: String,
    /// 运营商。
    #[serde(default)]
    pub isp: String,
}

/// 单个广播推送服务器。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiscBroadcastServer {
    /// 服务器域名。
    #[serde(default)]
    pub domain: String,
    /// TCP 端口。
    #[serde(default)]
    pub tcp_port: u16,
    /// WSS 端口。
    #[serde(default)]
    pub wss_port: u16,
    /// WS 端口。
    #[serde(default)]
    pub ws_port: u16,
}

/// `/x/web-interface/broadcast/servers` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiscBroadcastServers {
    /// 域名列表。
    #[serde(default)]
    pub domain: String,
    /// 服务器列表。
    #[serde(default)]
    pub servers: Option<Vec<MiscBroadcastServer>>,
}

impl<'a> MiscClient<'a> {
    /// 查询当前 IP 的地理位置（主站接口）。
    pub async fn zone(&self) -> BpiResult<MiscZoneInfo> {
        self.client
            .get(ZONE_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("misc.zone")
            .await
    }

    /// 查询当前 IP 的地理位置（直播接口）。
    pub async fn live_ip_info(&self) -> BpiResult<MiscLiveIpInfo> {
        self.client
            .get(LIVE_IP_INFO_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("misc.live_ip_info")
            .await
    }

    /// 查询全站广播推送服务器列表。
    pub async fn broadcast_servers(&self) -> BpiResult<MiscBroadcastServers> {
        self.client
            .get(BROADCAST_SERVERS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("misc.broadcast_servers")
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn zone_envelope_decodes_location_fields() -> BpiResult<()> {
        let payload = ApiEnvelope::<MiscZoneInfo>::from_slice(
            r#"{"code":0,"message":"0","ttl":1,"data":{"addr":"127.0.0.1","country":"中国","province":"上海","city":"上海","isp":"cn","longitude":121.4,"latitude":31.2,"zone_id":4308992,"country_code":86}}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert_eq!(payload.country, "中国");
        assert_eq!(payload.country_code, 86);
        Ok(())
    }

    #[test]
    fn broadcast_envelope_decodes_server_ports() -> BpiResult<()> {
        let payload = ApiEnvelope::<MiscBroadcastServers>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"domain":"broadcast.chat.bilibili.com","servers":[{"domain":"broadcast.chat.bilibili.com","tcp_port":2243,"wss_port":443,"ws_port":2244}]}}"#,
        )?
        .into_payload()?;

        let servers = payload.servers.expect("servers should decode");
        assert_eq!(servers[0].tcp_port, 2243);
        Ok(())
    }

    #[test]
    fn zone_endpoints_match_documented_urls() {
        assert_eq!(
            ZONE_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/zone"
        );
        assert_eq!(
            LIVE_IP_INFO_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-room/v1/index/getIpInfo"
        );
        assert_eq!(
            BROADCAST_SERVERS_ENDPOINT,
            "https://api.bilibili.com/x/web-interface/broadcast/servers"
        );
    }
}
