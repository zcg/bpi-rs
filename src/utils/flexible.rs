//! 宽容反序列化：B 站同一语义字段在不同接口/版本里时而 `int` 时而 `bool`。
//!
//! 典型例子是"是否已点赞/收藏/关注"这类标记：文档与实测里两种表示都出现过
//! （`x/web-interface/archive/relation` 用 `1`/`0`，部分接口用 `true`/`false`）。
//! 用 `bool` 建模时，`serde_json` **不会**把 JSON 整数 `1` 解成 `true`——直接报
//! `invalid type: integer 1, expected a boolean`，整个响应因此解不出来；而这类接口
//! 往往只在**登录态**才返回非默认值，于是"游客能跑、登录就炸"，且没有契约
//! fixture 兜底（未登录时返回的是失败码）。
//!
//! 这里的反序列化同时接受 bool / 整数 / 数字字符串，把它们统一收敛成 `bool`：
//! 对调用方语义不变，对上游表示差异免疫。
//!
//! 判定规则：`true` / 非零整数 / 非零数字字符串 / `"true"` → `true`；
//! `false` / `0` / `null` / 缺失 → `false`；其它形态（对象、数组、无意义字符串）
//! 视为上游异常，返回错误而不是悄悄猜一个值。

use std::fmt;

use serde::{
    Deserializer,
    de::{Error, Unexpected, Visitor},
};

/// 宽松布尔反序列化器。
pub fn deserialize<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_any(FlexibleBoolVisitor)
}

struct FlexibleBoolVisitor;

impl Visitor<'_> for FlexibleBoolVisitor {
    type Value = bool;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a bool, an integer, or a numeric/bool string")
    }

    fn visit_bool<E: Error>(self, value: bool) -> Result<bool, E> {
        Ok(value)
    }

    fn visit_i64<E: Error>(self, value: i64) -> Result<bool, E> {
        Ok(value != 0)
    }

    fn visit_u64<E: Error>(self, value: u64) -> Result<bool, E> {
        Ok(value != 0)
    }

    fn visit_f64<E: Error>(self, value: f64) -> Result<bool, E> {
        Ok(value != 0.0)
    }

    fn visit_str<E: Error>(self, value: &str) -> Result<bool, E> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "0" | "false" | "no" | "null" => Ok(false),
            _ => match value.trim().parse::<i64>() {
                Ok(number) => Ok(number != 0),
                // 只接受明确的布尔字面量；其余字符串视为上游异常
                Err(_) => match value.trim().to_ascii_lowercase().as_str() {
                    "true" | "yes" => Ok(true),
                    _ => Err(E::invalid_value(Unexpected::Str(value), &self)),
                },
            },
        }
    }

    fn visit_unit<E: Error>(self) -> Result<bool, E> {
        Ok(false)
    }

    fn visit_none<E: Error>(self) -> Result<bool, E> {
        Ok(false)
    }
}

/// `#[serde(default, deserialize_with = "flexible::bool")]` 的简写。
pub fn bool_field<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize(deserializer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize)]
    struct Flags {
        #[serde(default, deserialize_with = "bool_field")]
        like: bool,
        #[serde(default, deserialize_with = "bool_field")]
        favorite: bool,
    }

    fn parse(body: &str) -> Result<Flags, serde_json::Error> {
        serde_json::from_str(body)
    }

    /// 上游用整数表示标记时（文档与实测的 `archive/relation` 就是这种）。
    #[test]
    fn integer_flags_decode() {
        let flags = parse(r#"{"like":1,"favorite":0}"#).expect("int 标记应能解出");

        assert!(flags.like);
        assert!(!flags.favorite);
    }

    /// 上游用原生布尔表示时。
    #[test]
    fn bool_flags_decode() {
        let flags = parse(r#"{"like":true,"favorite":false}"#).expect("bool 标记应能解出");

        assert!(flags.like);
        assert!(!flags.favorite);
    }

    /// 字符串形态（部分接口把标记序列化成字符串）。
    #[test]
    fn string_flags_decode() {
        let flags = parse(r#"{"like":"1","favorite":"0"}"#).expect("字符串标记应能解出");

        assert!(flags.like);
        assert!(!flags.favorite);
    }

    /// 字段缺失时走 `default`，不因缺字段整体失败。
    #[test]
    fn missing_flags_default_to_false() {
        let flags = parse(r#"{}"#).expect("缺字段应能解出");

        assert!(!flags.like);
        assert!(!flags.favorite);
    }

    #[test]
    fn null_flag_is_false() {
        let flags = parse(r#"{"like":null}"#).expect("null 应视为 false");

        assert!(!flags.like);
    }

    /// 对象/数组这类无法判定的形态必须报错——悄悄猜值比报错更糟。
    #[test]
    fn object_flag_is_rejected() {
        assert!(parse(r#"{"like":{"nested":1}}"#).is_err());
        assert!(parse(r#"{"like":[1]}"#).is_err());
        assert!(parse(r#"{"like":"maybe"}"#).is_err());
    }
}
