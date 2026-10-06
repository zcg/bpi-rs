//! 杂项

pub mod b23tv;
pub mod buvid;
mod client;
pub mod emote;
pub mod fingerprint;
pub mod gaia;
pub mod media;
pub mod params;
pub mod server_time;
pub mod shop;
pub mod sign;
pub mod zone;

pub use b23tv::ShortLinkData;
pub use buvid::{Buvid3Data, BuvidData};
pub use client::MiscClient;
pub use emote::{
    EmoteBusiness, EmoteItem, EmotePackage, EmotePackageDetail, EmotePackageMutationParams,
    EmotePackageParams, EmotePanel, EmotePanelParams,
};
pub use fingerprint::{dm_img_query_pairs, gen_buvid_fp, try_look_dm_img_pairs};
pub use gaia::{
    DynamicEntrance, GaiaActivateBuvidPayload, GaiaGeetestParams, GaiaVgateRegisterData,
    GaiaVgateRegisterParams, GaiaVgateValidateData, GaiaVgateValidateParams,
};
pub use media::{
    BgmDetail, BgmIdParams, BgmRecommendList, BgmWishState, BgmWishUpdateParams, MatchInfo,
};
pub use params::MiscB23ShortLinkParams;
pub use server_time::MiscServerTime;
pub use shop::SpaceShopParams;
pub use sign::bili_ticket::{NavData, TicketData};
pub use zone::{MiscBroadcastServer, MiscBroadcastServers, MiscLiveIpInfo, MiscZoneInfo};
