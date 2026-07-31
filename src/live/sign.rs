//! 直播签到与解除禁言接口
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/live)

use serde::{Deserialize, Serialize};

use crate::ids::RoomId;
use crate::live::client::LiveClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const DO_SIGN_ENDPOINT: &str = "https://api.live.bilibili.com/xlive/web-ucenter/v1/sign/DoSign";
const SIGN_INFO_ENDPOINT: &str =
    "https://api.live.bilibili.com/xlive/web-ucenter/v1/sign/WebGetSignInfo";
const LAST_MONTH_SIGN_DAYS_ENDPOINT: &str =
    "https://api.live.bilibili.com/sign/getLastMonthSignDays";
const DEL_ROOM_BLOCK_USER_ENDPOINT: &str =
    "https://api.live.bilibili.com/banned_service/v1/Silent/del_room_block_user";

/// `/xlive/web-ucenter/v1/sign/WebGetSignInfo` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveSignInfo {
    /// 今日签到奖励信息。
    #[serde(default)]
    pub text: String,
    /// 连续签到奖励信息。
    #[serde(default, rename = "specialText")]
    pub special_text: String,
    /// 签到状态，`1` 表示今日已签到。
    #[serde(default)]
    pub status: i32,
    /// 当月总天数。
    #[serde(default, rename = "allDays")]
    pub all_days: u32,
    /// 当前年份。
    #[serde(default, rename = "curYear")]
    pub cur_year: i32,
    /// 当前月份。
    #[serde(default, rename = "curMonth")]
    pub cur_month: u32,
    /// 当前日期。
    #[serde(default, rename = "curDay")]
    pub cur_day: u32,
    /// 当月已签到天数。
    #[serde(default, rename = "hadSignDays")]
    pub had_sign_days: u32,
    /// 当月已签到的日期列表。
    #[serde(default, rename = "signDaysList")]
    pub sign_days_list: Vec<u32>,
    /// 当月有特殊奖励的签到日期列表。
    #[serde(default, rename = "signBonusDaysList")]
    pub sign_bonus_days_list: Vec<u32>,
}

/// `/sign/getLastMonthSignDays` 返回的载荷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveLastMonthSignDays {
    /// 上月已签到的日期列表。
    #[serde(default, rename = "days")]
    pub days: Vec<u32>,
}

/// `/banned_service/v1/Silent/del_room_block_user` 的参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveUnbanParams {
    room_id: RoomId,
    block_id: u64,
}

impl LiveUnbanParams {
    /// 创建解除禁言参数。
    ///
    /// `block_id` 是禁言记录 ID，可从禁言列表接口获取。
    ///
    /// # Errors
    ///
    /// `block_id` 为 0 时返回 [`BpiError::InvalidParameter`]。
    pub fn new(room_id: RoomId, block_id: u64) -> BpiResult<Self> {
        if block_id == 0 {
            return Err(BpiError::invalid_parameter("id", "id must be non-zero"));
        }

        Ok(Self { room_id, block_id })
    }

    pub(crate) fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        vec![
            ("roomid", self.room_id.to_string()),
            ("id", self.block_id.to_string()),
            ("csrf_token", csrf.to_string()),
            ("csrf", csrf.to_string()),
            ("visit_id", String::new()),
        ]
    }
}

impl<'a> LiveClient<'a> {
    /// 执行直播签到。
    pub async fn do_sign(&self) -> BpiResult<Option<serde_json::Value>> {
        self.client
            .get(DO_SIGN_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_optional_payload("live.do_sign")
            .await
    }

    /// 查询本月直播签到信息。
    pub async fn sign_info(&self) -> BpiResult<LiveSignInfo> {
        self.client
            .get(SIGN_INFO_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.sign_info")
            .await
    }

    /// 查询上月直播签到天数。
    pub async fn last_month_sign_days(&self) -> BpiResult<LiveLastMonthSignDays> {
        self.client
            .get(LAST_MONTH_SIGN_DAYS_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("live.last_month_sign_days")
            .await
    }

    /// 解除直播间内某条禁言记录。
    pub async fn unban_user(&self, params: LiveUnbanParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(DEL_ROOM_BLOCK_USER_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("live.unban_user")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    const TEST_ROOM_ID: u64 = 1_016_818;

    fn room_id() -> BpiResult<RoomId> {
        RoomId::new(TEST_ROOM_ID)
    }

    #[test]
    fn unban_params_duplicate_csrf_fields() -> BpiResult<()> {
        let params = LiveUnbanParams::new(room_id()?, 42)?;

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("roomid", TEST_ROOM_ID.to_string()),
                ("id", "42".to_string()),
                ("csrf_token", "csrf-token".to_string()),
                ("csrf", "csrf-token".to_string()),
                ("visit_id", String::new()),
            ]
        );
        Ok(())
    }

    #[test]
    fn unban_params_reject_zero_block_id() -> BpiResult<()> {
        let err = LiveUnbanParams::new(room_id()?, 0).unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter { field: "id", .. }
        ));
        Ok(())
    }

    #[test]
    fn sign_info_envelope_decodes_camel_case_fields() -> BpiResult<()> {
        let payload = ApiEnvelope::<LiveSignInfo>::from_slice(
            br#"{"code":0,"message":"0","ttl":1,"data":{"text":"","specialText":"","status":1,"allDays":31,"curMonth":1,"curYear":2026,"curDay":5,"curData":"2026-01-05","hadSignDays":3,"newTask":0,"signDaysList":[1,2,5],"signBonusDaysList":[5]}}"#,
        )?
        .into_payload()?;

        assert_eq!(payload.had_sign_days, 3);
        assert_eq!(payload.sign_days_list, vec![1, 2, 5]);
        assert_eq!(payload.sign_bonus_days_list, vec![5]);
        Ok(())
    }

    #[test]
    fn live_sign_endpoints_match_documented_urls() {
        assert_eq!(
            DO_SIGN_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-ucenter/v1/sign/DoSign"
        );
        assert_eq!(
            SIGN_INFO_ENDPOINT,
            "https://api.live.bilibili.com/xlive/web-ucenter/v1/sign/WebGetSignInfo"
        );
        assert_eq!(
            LAST_MONTH_SIGN_DAYS_ENDPOINT,
            "https://api.live.bilibili.com/sign/getLastMonthSignDays"
        );
        assert_eq!(
            DEL_ROOM_BLOCK_USER_ENDPOINT,
            "https://api.live.bilibili.com/banned_service/v1/Silent/del_room_block_user"
        );
    }
}
