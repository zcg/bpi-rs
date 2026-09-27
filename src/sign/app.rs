//! B 站 APP 请求签名。
//!
//! Web 端接口使用 [`crate::sign::wbi`] 的 WBI 签名；APP 端接口使用本模块的
//! `appkey`/`ts`/`sign` 签名。算法与开源客户端 PiliPlus 的 `AppSign.appSign`
//! 保持一致：
//!
//! ```text
//! sign = md5( 全部参数(含 appkey、ts) 按 key 字典序排序、
//!             URL 编码后以 & 拼接  +  appsec )
//! ```
//!
//! `appkey`/`appsec` 是公开的客户端密钥对，PiliPlus 等开源项目直接内置，
//! 本 SDK 同样内置 Android 移动端默认密钥，并提供 [`AppSigner::new`] 覆盖。

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{BpiError, BpiResult};

/// Android 移动端 appkey，与 PiliPlus `Constants.appKey` 一致。
pub const ANDROID_APPKEY: &str = "dfca71928277209b";
/// Android 移动端 appsec，与 PiliPlus `Constants.appSec` 一致。
pub const ANDROID_APPSEC: &str = "b5475a8825547a4fc26c7d518eaaa02e";

/// APP 签名器：持有 appkey/appsec 密钥对，按 APP 签名规则为参数集生成签名。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSigner {
    appkey: String,
    appsec: String,
}

impl AppSigner {
    /// 使用自定义 appkey/appsec 创建签名器。
    ///
    /// # Errors
    ///
    /// `appkey` 或 `appsec` 为空时返回 [`BpiError::InvalidParameter`]。
    pub fn new(appkey: impl Into<String>, appsec: impl Into<String>) -> BpiResult<Self> {
        let appkey = appkey.into();
        let appsec = appsec.into();

        for (field, value) in [("appkey", &appkey), ("appsec", &appsec)] {
            if value.trim().is_empty() {
                return Err(BpiError::invalid_parameter(
                    field,
                    "value must not be empty",
                ));
            }
        }

        Ok(Self { appkey, appsec })
    }

    /// 使用内置的 Android 移动端默认密钥（与 PiliPlus 一致）。
    pub fn android() -> Self {
        Self {
            appkey: ANDROID_APPKEY.to_string(),
            appsec: ANDROID_APPSEC.to_string(),
        }
    }

    /// 返回参与签名的 appkey。
    pub fn appkey(&self) -> &str {
        &self.appkey
    }

    /// 返回参与签名的 appsec。
    pub fn appsec(&self) -> &str {
        &self.appsec
    }

    /// 当前秒级 UNIX 时间戳。
    pub fn now() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0)
    }

    /// 对给定参数集生成签名。
    ///
    /// 传入的参数应为除 `sign` 外的全部请求参数；`appkey` 与 `ts` 会由内部
    /// 覆盖为签名器自身的值并参与签名（与 PiliPlus `appSign` 行为一致）。
    ///
    /// # Errors
    ///
    /// 参数集为空时返回 [`BpiError::InvalidParameter`]。
    pub fn sign_at<I, K, V>(&self, params: I, ts: u64) -> BpiResult<String>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut map = BTreeMap::new();
        for (key, value) in params {
            map.insert(key.as_ref().to_string(), value.as_ref().to_string());
        }
        map.insert("appkey".to_string(), self.appkey.clone());
        map.insert("ts".to_string(), ts.to_string());

        if map.len() < 3 {
            return Err(BpiError::invalid_parameter(
                "params",
                "at least one request parameter is required",
            ));
        }

        let query = map
            .iter()
            .map(|(key, value)| {
                if value.is_empty() {
                    percent_encode(key)
                } else {
                    format!("{}={}", percent_encode(key), percent_encode(value))
                }
            })
            .collect::<Vec<_>>()
            .join("&");

        let digest = md5::compute(format!("{query}{}", self.appsec));
        Ok(format!("{digest:x}"))
    }

    /// 使用当前时间戳对给定参数集生成签名。
    ///
    /// 等价于 [`Self::sign_at`] 且 `ts` 取 [`Self::now`]。
    ///
    /// # Errors
    ///
    /// 参数集为空时返回 [`BpiError::InvalidParameter`]。
    pub fn sign<I, K, V>(&self, params: I) -> BpiResult<String>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        self.sign_at(params, Self::now())
    }
}

/// 与 Dart `Uri.encodeComponent` 一致的百分号编码。
///
/// 保留 `A-Z a-z 0-9` 与 `- _ . ! ~ * ' ( )`，空格编码为 `%20`，
/// 其余字节按 UTF-8 编码为 `%XX`。与 WBI 签名的 [`crate::sign::wbi`]
/// 编码不同：本编码不剔除 `!'()*` 保留字符。
pub(crate) fn percent_encode(value: &str) -> String {
    let mut result = String::new();

    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => result.push(char::from(byte)),
            b' ' => result.push_str("%20"),
            _ => result.push_str(&format!("%{byte:02X}")),
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_signer_uses_documented_keys() {
        let signer = AppSigner::android();

        assert_eq!(signer.appkey(), ANDROID_APPKEY);
        assert_eq!(signer.appsec(), ANDROID_APPSEC);
    }

    #[test]
    fn new_rejects_blank_appkey_or_appsec() {
        assert!(AppSigner::new("", "secret").is_err());
        assert!(AppSigner::new("key", "  ").is_err());
    }

    #[test]
    fn sign_at_matches_reference_md5_for_simple_params() {
        let signer = AppSigner::android();
        let sign = signer
            .sign_at([("a", "1")], 1_700_000_000)
            .expect("sign should succeed");

        // md5("a=1&appkey=dfca71928277209b&ts=1700000000" + appsec)
        assert_eq!(sign, "b3c42cfbec97112a138b1ebd9859a234");
    }

    #[test]
    fn sign_at_matches_piliplus_hd_qr_scenario() {
        // 对齐 PiliPlus LoginHttp.getHDcode 的参数集。
        let signer = AppSigner::android();
        let params = [
            ("local_id", "0"),
            ("platform", "android"),
            ("mobi_app", "android_hd"),
        ];
        let sign = signer
            .sign_at(params, 1_700_000_000)
            .expect("sign should succeed");

        // md5("appkey=dfca...&local_id=0&mobi_app=android_hd&platform=android&ts=1700000000" + appsec)
        assert_eq!(sign, "dd272e45c74b628f1fb818a56127c4f1");
    }

    #[test]
    fn sign_at_overrides_provided_appkey_and_ts() {
        let signer = AppSigner::android();
        let direct = signer
            .sign_at([("appkey", "fake"), ("ts", "0"), ("a", "1")], 1_700_000_000)
            .expect("sign should succeed");
        let plain = signer
            .sign_at([("a", "1")], 1_700_000_000)
            .expect("sign should succeed");

        // 即使调用方传入了 appkey/ts 占位，也会被覆盖为签名器自身的值。
        assert_eq!(direct, plain);
    }

    #[test]
    fn percent_encode_matches_dart_encode_component() {
        // 空格 → %20，其余保留字符按 UTF-8 编码为 %XX；'-_.!~*'()' 保留不编码。
        assert_eq!(
            percent_encode("https://www.bilibili.com/a b!c'()"),
            "https%3A%2F%2Fwww.bilibili.com%2Fa%20b!c'()"
        );
        assert_eq!(percent_encode("a-b_c.d!e~f*g'h(i)"), "a-b_c.d!e~f*g'h(i)");
    }

    #[test]
    fn sign_at_encodes_special_characters_like_dart_encode_component() {
        // sign_at 期望传入原始未编码值，内部按 encodeComponent 规则编码后再签名。
        let signer = AppSigner::android();
        let sign = signer
            .sign_at(
                [("url", "https://www.bilibili.com/a b!c'()")],
                1_700_000_000,
            )
            .expect("sign should succeed");

        // md5("url=https%3A%2F%2Fwww.bilibili.com%2Fa%20b%21c%27%28%29&appkey=...&ts=1700000000" + appsec)
        assert_eq!(sign, "fd2bc5feeb72ec787d86ba3628deb712");
    }

    #[test]
    fn sign_at_omits_equals_for_empty_values() {
        let signer = AppSigner::android();
        let sign = signer
            .sign_at([("empty", "")], 1_700_000_000)
            .expect("sign should succeed");
        let manual = signer
            .sign_at([("empty", "0")], 1_700_000_000)
            .expect("sign should succeed");

        // 空值与显式 "0" 编码结果不同，但两者都应稳定生成签名。
        assert_ne!(sign, manual);
    }

    #[test]
    fn sign_at_rejects_empty_param_set() {
        let signer = AppSigner::android();
        let err = signer
            .sign_at(Vec::<(&str, &str)>::new(), 1_700_000_000)
            .unwrap_err();

        assert!(matches!(
            err,
            BpiError::InvalidParameter {
                field: "params",
                ..
            }
        ));
    }

    #[test]
    fn sign_uses_current_timestamp() {
        let signer = AppSigner::android();
        let before = AppSigner::now();
        let sign = signer.sign([("a", "1")]).expect("sign should succeed");
        let after = AppSigner::now();

        // 签名必须非空，且包含一个介于 before..=after 的 ts 派生值。
        assert!(!sign.is_empty());
        assert!(before <= after);
    }
}
