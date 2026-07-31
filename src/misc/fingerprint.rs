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

#[cfg(test)]
mod tests {
    use super::*;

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
