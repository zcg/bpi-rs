//! 云端弹幕屏蔽规则接口
//!
//! 参考 PiliPlus `DanmakuFilterHttp` 的实际调用参数：
//! 查询当前账号的云端屏蔽规则，以及按类型添加或删除规则。

use serde::{Deserialize, Serialize};

use crate::danmaku::DanmakuClient;
use crate::{BilibiliRequest, BpiError, BpiResult};

const FILTER_USER_ENDPOINT: &str = "https://api.bilibili.com/x/dm/filter/user";
const FILTER_USER_ADD_ENDPOINT: &str = "https://api.bilibili.com/x/dm/filter/user/add";
const FILTER_USER_DEL_ENDPOINT: &str = "https://api.bilibili.com/x/dm/filter/user/del";

/// 屏蔽规则类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DanmakuFilterKind {
    /// 关键词。
    #[default]
    Keyword,
    /// 正则表达式。
    Regex,
    /// 用户 mid。
    User,
}

impl DanmakuFilterKind {
    fn as_form_value(self) -> &'static str {
        match self {
            Self::Keyword => "0",
            Self::Regex => "1",
            Self::User => "2",
        }
    }
}

/// 单条屏蔽规则。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DanmakuFilterRule {
    /// 规则 ID。
    #[serde(default)]
    pub id: u64,
    /// 规则类型。
    #[serde(default)]
    pub r#type: i32,
    /// 屏蔽内容。
    #[serde(default)]
    pub filter: String,
}

/// `/x/dm/filter/user` 返回的载荷。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DanmakuFilterList {
    /// 规则列表。
    #[serde(default)]
    pub rule: Vec<DanmakuFilterRule>,
    /// 提示文本。
    #[serde(default)]
    pub toast: String,
    /// 规则是否生效。
    #[serde(default)]
    pub valid: bool,
}

/// 添加或删除屏蔽规则的参数。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DanmakuFilterMutationParams {
    kind: DanmakuFilterKind,
    filter: String,
    ids: Vec<u64>,
}

impl DanmakuFilterMutationParams {
    /// 创建添加屏蔽规则参数。
    ///
    /// # Errors
    ///
    /// 屏蔽内容为空时返回 [`BpiError::InvalidParameter`]。
    pub fn add(kind: DanmakuFilterKind, filter: impl Into<String>) -> BpiResult<Self> {
        let filter = filter.into();
        if filter.trim().is_empty() {
            return Err(BpiError::invalid_parameter(
                "filter",
                "filter must not be empty",
            ));
        }

        Ok(Self {
            kind,
            filter,
            ids: Vec::new(),
        })
    }

    /// 创建删除屏蔽规则参数（按规则 ID）。
    ///
    /// # Errors
    ///
    /// ID 列表为空时返回 [`BpiError::InvalidParameter`]。
    pub fn delete(ids: impl IntoIterator<Item = u64>) -> BpiResult<Self> {
        let ids: Vec<u64> = ids.into_iter().collect();
        if ids.is_empty() {
            return Err(BpiError::invalid_parameter(
                "ids",
                "at least one id is required",
            ));
        }

        Ok(Self {
            kind: DanmakuFilterKind::Keyword,
            filter: String::new(),
            ids,
        })
    }

    fn form_pairs(&self, csrf: &str) -> Vec<(&'static str, String)> {
        let mut pairs = vec![("csrf", csrf.to_string())];
        if !self.ids.is_empty() {
            pairs.push((
                "ids",
                self.ids
                    .iter()
                    .map(u64::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        } else {
            pairs.push(("type", self.kind.as_form_value().to_string()));
            pairs.push(("filter", self.filter.clone()));
        }
        pairs
    }
}

impl<'a> DanmakuClient<'a> {
    /// 查询当前账号的云端弹幕屏蔽规则。
    pub async fn filter_list(&self) -> BpiResult<DanmakuFilterList> {
        self.client
            .get(FILTER_USER_ENDPOINT)
            .with_bilibili_headers()
            .send_bpi_payload("danmaku.filter_list")
            .await
    }

    /// 添加一条云端弹幕屏蔽规则。
    pub async fn filter_add(
        &self,
        params: DanmakuFilterMutationParams,
    ) -> BpiResult<DanmakuFilterRule> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FILTER_USER_ADD_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_payload("danmaku.filter_add")
            .await
    }

    /// 删除云端弹幕屏蔽规则。
    pub async fn filter_delete(&self, params: DanmakuFilterMutationParams) -> BpiResult<()> {
        let csrf = self.client.csrf()?;

        self.client
            .post(FILTER_USER_DEL_ENDPOINT)
            .with_bilibili_headers()
            .form(&params.form_pairs(&csrf))
            .send_bpi_optional_payload::<serde_json::Value>("danmaku.filter_delete")
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApiEnvelope;

    #[test]
    fn add_params_serialize_kind_and_filter() -> BpiResult<()> {
        let params = DanmakuFilterMutationParams::add(DanmakuFilterKind::Regex, "^广告")?;

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("csrf", "csrf-token".to_string()),
                ("type", "1".to_string()),
                ("filter", "^广告".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn add_params_reject_blank_filter() {
        assert!(DanmakuFilterMutationParams::add(DanmakuFilterKind::Keyword, " ").is_err());
    }

    #[test]
    fn delete_params_join_ids() -> BpiResult<()> {
        let params = DanmakuFilterMutationParams::delete([1, 2, 3])?;

        assert_eq!(
            params.form_pairs("csrf-token"),
            vec![
                ("csrf", "csrf-token".to_string()),
                ("ids", "1,2,3".to_string()),
            ]
        );
        Ok(())
    }

    #[test]
    fn delete_params_reject_empty_ids() {
        assert!(DanmakuFilterMutationParams::delete(Vec::<u64>::new()).is_err());
    }

    #[test]
    fn filter_list_envelope_decodes_rules() -> BpiResult<()> {
        let payload = ApiEnvelope::<DanmakuFilterList>::from_slice(
            r#"{"code":0,"message":"0","ttl":1,"data":{"rule":[{"id":1,"type":0,"filter":"广告"}],"toast":"","valid":true}}"#
                .as_bytes(),
        )?
        .into_payload()?;

        assert!(payload.valid);
        assert_eq!(payload.rule.len(), 1);
        assert_eq!(payload.rule[0].filter, "广告");
        Ok(())
    }

    #[test]
    fn filter_endpoints_match_documented_urls() {
        assert_eq!(
            FILTER_USER_ENDPOINT,
            "https://api.bilibili.com/x/dm/filter/user"
        );
        assert_eq!(
            FILTER_USER_ADD_ENDPOINT,
            "https://api.bilibili.com/x/dm/filter/user/add"
        );
        assert_eq!(
            FILTER_USER_DEL_ENDPOINT,
            "https://api.bilibili.com/x/dm/filter/user/del"
        );
    }
}
