//! SponsorBlock 第三方接口（非 B 站官方）
//!
//! 基于 [BilibiliSponsorBlock](https://github.com/hanydd/BilibiliSponsorBlock/wiki/API)
//! 服务端，默认基地址 `https://www.bsbsb.top`，可通过
//! [`SponsorBlockClient::with_server`] 自定义。
//!
//! 该模块独立于 B 站 API：不使用 B 站请求头与 cookie，
//! 所有接口无需登录。Release 风格请求可附加
//! `origin: PiliPlus` 与 `x-ext-version` 头。

mod client;
mod model;

pub use client::SponsorBlockClient;
pub use model::{
    ActionType, PortVideo, PostPortVideoRequest, PostSegment, PostSkipSegmentsRequest, SegmentItem,
    SegmentType, SponsorBlockVote, UserInfo, UserInfoValues,
};

pub(crate) const DEFAULT_SERVER: &str = "https://www.bsbsb.top";
