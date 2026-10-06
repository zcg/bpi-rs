//! B 站设备指纹与 WBI 风控辅助参数生成
//!
//! 参考 [lifeich1/bilibili-api-rs](https://github.com/lifeich1/bilibili-api-rs)
//! （源自 Passkou/bilibili-api 系）的本地指纹算法：
//!
//! - [`gen_buvid_fp`]：本地生成浏览器指纹 `buvid_fp`（murmur3_x64_128 哈希），
//!   可离线使用，减少对 `/x/frontend/finger/spi` 的依赖。
//! - [`dm_img_query_pairs`]：生成 wbi 接口的风控辅助参数
//!   `dm_img_list` / `dm_img_inter` / `dm_img_str` / `dm_cover_img_str`，
//!   附加后能降低部分接口的风控概率。

use crate::{BpiError, BpiResult};

/// 指纹模板中的动态键。
const FP_KEY_UUID: &str = "df35";
const FP_KEY_AB: &str = "54ef";
const FP_KEY_MILLIS: &str = "5062";

/// 生成一次 B 站设备指纹（`buvid_fp`）。
///
/// 使用标准浏览器指纹模板（内嵌资源），替换动态字段后做
/// `murmur3_x64_128(seed=31)` 哈希，取高低 64 位 hex 各去掉
/// 前两个字符拼接。调用方可将结果用作 `buvid3` cookie 的一部分，
/// 或配合 `ExClimbWuzhi` 激活接口使用。
pub fn gen_buvid_fp(uuid: &str) -> BpiResult<String> {
    if uuid.trim().is_empty() {
        return Err(BpiError::invalid_parameter(
            "uuid",
            "uuid must not be empty",
        ));
    }

    let payload = build_fingerprint_payload(uuid)?;
    let digest = murmur3::murmur3_x64_128(&mut payload.as_bytes(), 31)
        .map_err(|_| BpiError::parse("指纹哈希计算失败"))?;

    let low = (digest & u128::from(u64::MAX)) as u64;
    let high = (digest >> 64) as u64;
    let low_hex = format!("{low:x}");
    let high_hex = format!("{high:x}");

    Ok(format!(
        "{}{}",
        low_hex.split_at(2).1,
        high_hex.split_at(2).1
    ))
}

/// 构造指纹 payload：模板 + uuid + AB 配置 + 毫秒时间戳。
fn build_fingerprint_payload(uuid: &str) -> BpiResult<String> {
    let template: serde_json::Value =
        serde_json::from_str(include_str!("fingerprint_template.json"))
            .map_err(|_| BpiError::parse("指纹模板解析失败"))?;

    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| BpiError::parse("获取时间戳失败"))?
        .as_millis();

    let mut data = template
        .as_object()
        .cloned()
        .ok_or_else(|| BpiError::parse("指纹模板不是对象"))?;
    data.insert(FP_KEY_UUID.to_string(), serde_json::json!(uuid));
    data.insert(
        FP_KEY_AB.to_string(),
        serde_json::json!(include_str!("fingerprint_ab.txt")),
    );
    data.insert(FP_KEY_MILLIS.to_string(), serde_json::json!(millis));

    Ok(serde_json::Value::Object(data).to_string())
}

/// 生成 WBI 接口的风控辅助参数。
///
/// 返回的参数集：
/// - `dm_img_list`: `[]`
/// - `dm_img_inter`: `{"ds":[],"wh":[0,0,0],"of":[0,0,0]}`
/// - `dm_img_str`: 基于时间戳的 2 字符采样
/// - `dm_cover_img_str`: 基于时间戳的 2 字符采样
///
/// 用法：在调用 `sign_wbi_params` 之前把这些参数并入待签名参数，
/// 或在签名后附加到 query。
pub fn dm_img_query_pairs() -> Vec<(&'static str, String)> {
    let mut ts = now_secs();
    let dm_img_str = sample2_from_a_to_k(&mut ts);
    let dm_cover_img_str = sample2_from_a_to_k(&mut ts);

    vec![
        ("dm_img_list", "[]".to_string()),
        (
            "dm_img_inter",
            r#"{"ds":[],"wh":[0,0,0],"of":[0,0,0]}"#.to_string(),
        ),
        ("dm_img_str", dm_img_str),
        ("dm_cover_img_str", dm_cover_img_str),
    ]
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

/// 从时间戳采样生成 2 个字符（对齐 Passkou 系实现的 `SampleFromAK`）。
fn sample2_from_a_to_k(seed: &mut i64) -> String {
    if *seed < 0 {
        *seed = -*seed;
    }

    let mut u = (*seed % 11) as u32;
    *seed /= 11;
    let mut v = (*seed % 10) as u32;
    *seed /= 10;
    if v >= u {
        v += 1;
    }

    let cap_a = 'A' as u32;
    u += cap_a;
    v += cap_a;

    format!(
        "{}{}",
        char::from_u32(u).unwrap_or('A'),
        char::from_u32(v).unwrap_or('A')
    )
}

/// 生成**「免登录提档」专用的** `dm_img_*` 参数（形状像真实指纹的随机 base64）。
///
/// # 与 [`dm_img_query_pairs`] 的区别（这两个不是一回事，别混用）
///
/// | | [`dm_img_query_pairs`] | 本函数 |
/// |---|---|---|
/// | 用途 | **WBI 签名**接口的风控辅助参数 | `/x/player/wbi/playurl` 的 `try_look` 提档 |
/// | `dm_img_str` | **2 个字符**（时间戳采样，确定性） | 随机 base64，**16~64 字符** |
/// | `dm_cover_img_str` | **2 个字符** | 随机 base64，**32~128 字符** |
///
/// 那个 2 字符采样器是给 WBI 用的短确定性值；**它撑不起提档**。B 站校验
/// `try_look` 时看的是 `dm_img_*` 「**形状像不像指纹**」—— 真实 `buvid3`
/// 是 32+ 字符的 base64，2 个字符明显不是。
///
/// 这一点是**实测**来的：2026-10-06 实机验证时，先复用了
/// [`dm_img_query_pairs`]（2 字符），匿名请求仍然只拿到 360P/480P；
/// 换成"形状像指纹"的长随机 base64 之后才可能放行 720P+1080P。
/// BiliDesk 侧同样用的是随机 base64（`ApiClient.cs` 的 `RandomBase64`，
/// 16~64 / 32~128 字符）。
///
/// **随机源**：不引入 `rand` 依赖。用 `SystemTime` 纳秒 + 进程内
/// [`RandomState`] 的一次性种子 + 单调计数器喂一个 xorshift64* ——
/// 目的是"每次调用都不一样、长度与字符分布像 base64"，不需要密码学强度。
///
/// # 静默失败是设计好的
///
/// 这是一套启发式校验，B 站随时可能改判据（历史上已失效过两次）。所以调用方
/// 不该因它失败：最坏情况就是退回匿名默认的 360P/480P，不会让播放出错。
pub fn try_look_dm_img_pairs() -> Vec<(&'static str, String)> {
    vec![
        ("dm_img_list", "[]".to_string()),
        (
            "dm_img_inter",
            r#"{"ds":[],"wh":[0,0,0],"of":[0,0,0]}"#.to_string(),
        ),
        ("dm_img_str", random_base64(16, 64)),
        ("dm_cover_img_str", random_base64(32, 128)),
    ]
}

/// 随机 base64，长度落在 `[min_len, max_len]`（闭区间）。
///
/// 长度也随机：B 站看的是"形状像指纹"，长度本身也是形状的一部分，每次都取
/// 同一个固定长度反而更像程序生成的常量。
fn random_base64(min_len: usize, max_len: usize) -> String {
    let span = max_len.saturating_sub(min_len).saturating_add(1);
    let len = min_len + (next_random() % span as u64) as usize;
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    (0..len)
        .map(|_| ALPHABET[(next_random() % 64) as usize] as char)
        .collect()
}

/// xorshift64*：进程内状态，`next_random()` 单调取数。
///
/// 种子取两处熵：`SystemTime` 的纳秒（每次调用都变）与 [`RandomState`] 的哈希
/// （进程启动时随机，同一进程内恒定 —— 相当于一个 per-process 种子）。
/// 两者混合后再走 xorshift，避免"纳秒相同则序列相同"这种可预测序列。
fn next_random() -> u64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static STATE: AtomicU64 = AtomicU64::new(0);

    let mut s = STATE.load(Ordering::Relaxed);
    if s == 0 {
        // 首次：把「纳秒」与「进程随机种子」混成一个非零初值。
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        let mut h = RandomState::new().build_hasher();
        h.write_u64(nanos);
        s = h.finish() | 1; // |1 保证非零（xorshift 的零态会永远吐 0）
        STATE.store(s, Ordering::Relaxed);
    }
    // xorshift64*
    s ^= s >> 12;
    s ^= s << 25;
    s ^= s >> 27;
    STATE.store(s, Ordering::Relaxed);
    s.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 提档用的 `dm_img_*` 必须是"形状像指纹"的长度 —— 这正是 2 字符版本失败的原因。
    #[test]
    fn try_look_dm_img_values_are_fingerprint_shaped() {
        let pairs = try_look_dm_img_pairs();
        let get = |name: &str| {
            pairs
                .iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let s = get("dm_img_str");
        let cover = get("dm_cover_img_str");

        for (name, v, lo, hi) in [
            ("dm_img_str", &s, 16usize, 64usize),
            ("dm_cover_img_str", &cover, 32, 128),
        ] {
            assert!(v.len() >= lo && v.len() <= hi, "{name} 长度 {} 不在 [{lo},{hi}]", v.len());
            assert!(
                v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/'),
                "{name} 含 base64 之外的字符：{v}"
            );
        }
        assert_eq!(get("dm_img_list"), "[]");
        assert_eq!(get("dm_img_inter"), r#"{"ds":[],"wh":[0,0,0],"of":[0,0,0]}"#);
    }

    /// 两次调用必须不同 —— 否则就是一个"常量指纹"，那才是真的形状不对。
    #[test]
    fn try_look_dm_img_values_differ_between_calls() {
        let a = try_look_dm_img_pairs();
        let b = try_look_dm_img_pairs();
        assert_ne!(a, b, "连续两次生成必须不同");
    }

    /// 序列不能退化（xorshift 零态会永远吐 0）。
    #[test]
    fn random_sequence_does_not_collapse() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..64 {
            seen.insert(random_base64(16, 64));
        }
        assert!(
            seen.len() >= 60,
            "64 次随机 base64 只得到 {} 个不同值，序列退化了",
            seen.len()
        );
    }

    /// 刻意与 WBI 的 2 字符版本区分开：那个走 [`dm_img_query_pairs`]，不受影响。
    #[test]
    fn wbi_dm_img_pairs_still_returns_two_char_values() {
        let pairs = dm_img_query_pairs();
        let s = pairs
            .iter()
            .find(|(k, _)| *k == "dm_img_str")
            .map(|(_, v)| v.clone())
            .unwrap();
        assert_eq!(
            s.chars().count(),
            2,
            "WBI 用的那个仍是 2 字符短采样 —— 它与提档用的形状要求不同，别混用"
        );
    }

    #[test]
    fn buvid_fp_rejects_blank_uuid() {
        assert!(gen_buvid_fp(" ").is_err());
    }

    #[test]
    fn buvid_fp_returns_non_empty_hex() -> BpiResult<()> {
        let fp = gen_buvid_fp("uuid-1")?;

        assert!(!fp.is_empty());
        assert!(fp.chars().all(|ch| ch.is_ascii_hexdigit()));
        Ok(())
    }

    #[test]
    fn dm_img_pairs_contain_all_keys() {
        let pairs = dm_img_query_pairs();
        let keys: Vec<&str> = pairs.iter().map(|(key, _)| *key).collect();

        assert!(keys.contains(&"dm_img_list"));
        assert!(keys.contains(&"dm_img_inter"));
        assert!(keys.contains(&"dm_img_str"));
        assert!(keys.contains(&"dm_cover_img_str"));
    }

    #[test]
    fn dm_img_str_values_are_two_uppercase_letters() {
        let pairs = dm_img_query_pairs();
        let value = pairs
            .iter()
            .find(|(key, _)| *key == "dm_img_str")
            .map(|(_, value)| value.clone())
            .expect("dm_img_str 存在");

        assert_eq!(value.len(), 2);
        assert!(value.chars().all(|ch| ch.is_ascii_uppercase()));
    }

    #[test]
    fn sample2_is_in_a_to_k_range() {
        let mut ts = 1_700_000_000;
        let sample = sample2_from_a_to_k(&mut ts);

        assert_eq!(sample.len(), 2);
        assert!(sample.chars().all(|ch| ('A'..='K').contains(&ch)));
    }
}
