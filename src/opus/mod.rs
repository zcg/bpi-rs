//! 空间图文

mod client;
pub mod detail;
pub mod params;
pub mod space;

pub use client::OpusClient;
pub use detail::{
    OpusDetail, OpusDetailParams, OpusFavTopicList, OpusFeedList, OpusFeedParams,
    OpusTopicLikeAction, OpusTopicParams, OpusUploadedImage,
};
pub use params::{OpusSpaceFeedKind, OpusSpaceFeedParams};
pub use space::{SpaceCover, SpaceData, SpaceItem, SpaceStat};
