//! 视频主模块
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/video)
pub mod action;
pub mod appeal;
pub mod attribute_data;
pub mod client;
pub mod collection;
pub mod info;
pub mod interact_video;
pub mod interaction;
pub mod model;
pub mod online;
pub mod params;
pub mod pbp;
pub mod playback;
pub mod player;
pub mod recommend;
pub mod relation;
pub mod report;
pub mod snapshot;
pub mod subtitle;
pub mod summary;
pub mod tags;
pub mod video_zone;
pub mod video_zone_v2;
pub mod videostream_url;

pub use action::{
    VideoCoinParams, VideoCoinStatusData, VideoCoinStatusParams, VideoFavoriteParams,
    VideoLikeParams,
};
pub use client::VideoClient;
pub use collection::{
    CollectionArchiveSort, CollectionArchivesMutationParams, CollectionCreateAndAddArchivesParams,
    CollectionDeleteSeriesParams, CollectionUpdateSeriesParams,
    VideoCollectionHomeSeasonsSeriesParams, VideoCollectionSeasonsArchivesParams,
    VideoCollectionSeasonsSeriesParams, VideoCollectionSeriesArchivesParams,
    VideoCollectionSeriesInfoParams,
};
pub use interaction::{
    VideoCollectionDealParams, VideoCollectionDealResult, VideoFavouredParams, VideoFavouredStatus,
    VideoFeedDislikeParams, VideoFeedIndexAppParams, VideoHasLikeParams, VideoShareParams,
    VideoTripleParams, VideoTripleResult,
};
pub use model::{VideoDetail, VideoOwner, VideoPage, VideoRelated, VideoStat, VideoTag, VideoView};
pub use recommend::Dimension;
pub use params::{
    InteractiveVideoInfoParams, VideoAiSummaryParams, VideoDescParams, VideoDetailParams,
    VideoHomepageRecommendationsParams, VideoId, VideoOnlineTotalParams, VideoPageListParams,
    VideoPlayUrlParams, VideoPlayerInfoParams, VideoRelatedParams, VideoTagsParams,
    VideoViewParams,
};
pub use playback::{
    TvPlayUrlKind, TvPlayUrlParams, VideoAppealControl, VideoAppealParams, VideoAppealTag,
    VideoClickParams, VideoCoverPreviewParams, VideoHeartbeatParams, VideoProgressBarData,
    VideoProgressBarEvents, VideoProgressBarParams, VideoShot, VideoShotParams,
};
pub use relation::{
    PgcEpisodeCommunity, PgcEpisodeCommunityParams, VideoRelationParams, VideoRelationStatus,
};
pub use report::VideoWatchProgressParams;
pub use subtitle::{SubtitleContent, SubtitleFormat, SubtitleLine, SubtitleParams};
