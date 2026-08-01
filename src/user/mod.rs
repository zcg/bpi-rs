//! 用户
//!
//! [查看 API 文档](https://github.com/SocialSisterYi/bilibili-API-collect/tree/master/docs/user)

pub mod batch;
pub mod client;
pub mod contract;
pub mod info;
pub mod medals;
pub mod member_profile;
pub mod model;
pub mod official_role;
pub mod params;
pub mod privacy;
pub mod register;
pub mod relation;
pub mod search;
pub mod space;
pub mod space_setting;
pub mod status_number;

pub use client::UserClient;
pub use contract::{UserContractAddParams, UserContractMessageParams};
pub use model::{
    UserAlbumCount, UserBangumiFollow, UserBangumiFollowList, UserBangumiLatestEpisode,
    UserBangumiRating, UserBatchCard, UserBatchInfo, UserBatchVip, UserCardProfile,
    UserCardSummary, UserFollowTag, UserFollower, UserFollowers, UserFollowing, UserFollowings,
    UserMedalInfo, UserMedalOwnerInfo, UserMedalWall, UserMedalWallItem, UserNameToUid,
    UserNameToUidItem, UserNavStat, UserNavStatPair, UserOfficialSummary,
    UserRelationOfficialVerify, UserRelationStat, UserSpaceLiveRoom, UserSpaceNotice,
    UserSpaceProfile, UserUpStat, UserUpStatArchive, UserUpStatArticle, UserUploadedVideo,
    UserUploadedVideoList, UserUploadedVideos, UserUploadedVideosButton, UserUploadedVideosPage,
    UserVipSummary,
};
pub use params::{
    UserAlbumCountParams, UserBangumiFollowKind, UserBangumiFollowListParams, UserCardParams,
    UserCardPhoto, UserCardsParams, UserFollowersParams, UserFollowingsParams, UserInfosParams,
    UserMedalWallParams, UserNameToUidParams, UserNavStatParams, UserRelationStatParams,
    UserSpaceNoticeParams, UserSpaceParams, UserUpStatParams, UserUploadedVideoOrder,
    UserUploadedVideosParams,
};
pub use member_profile::{MemberProfileKind, MemberProfileUpdateParams};
pub use privacy::{
    UserRecentVideoParams, UserRelationDetail, UserRelationQueryParams, UserReportParams,
    UserSpacePrivacyModifyParams, UserSpacePrivacySetting,
};
pub use relation::{
    ModifyRelationResponseData, RelationAction, RelationSource, UserGroupCreateParams,
    UserGroupDeleteParams, UserGroupMoveUsersParams, UserGroupUpdateParams, UserGroupUsersParams,
    UserModifyRelationParams,
};
pub use space::UserSpaceNoticeSetParams;
pub use space_setting::{
    UserFollowingsSearchParams, UserRelationPageParams, UserRelationsParams, UserSpaceArchive,
    UserSpaceArchiveParams, UserSpaceMidParams, UserSpaceTagEntry, UserSpaceTagsParams,
};
