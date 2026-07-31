//! 收藏夹

pub mod action;
mod client;
pub mod info;
pub mod list;
pub mod media_list;
pub mod params;
pub mod subscribe;

pub use client::FavClient;
pub use list::FavListDetailParams;
pub use media_list::{MediaListData, MediaListHistoryParams, MediaListParams, SpaceFavParams};
pub use params::{
    FavCollectedListParams, FavCreatedListParams, FavFolderAddParams, FavFolderDeleteParams,
    FavFolderEditParams, FavFolderInfoParams, FavResourceBatchDeleteParams, FavResourceCleanParams,
    FavResourceIdsParams, FavResourceInfosParams, FavResourceTransferParams,
};
pub use subscribe::{
    FavBatchDealParams, FavCreatedPagedParams, FavFolderSortParams, FavFolderSubscribeParams,
    FavResourceSortParams, FavSeasonList, FavSeasonListParams, FavSeasonSubscribeParams,
    FavUnfavAllParams,
};
