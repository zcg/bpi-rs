//! 搜索

pub mod all;
pub mod client;
pub mod hot;

mod result;
mod search_params;
pub mod suggest;
pub mod suggest_api;

mod typed;

pub use all::{
    SearchAllData, SearchAllGroup, SearchAllParams, SearchSquareData, SearchSquareParams,
    SearchTopicParams, SearchTrending, SearchTrendingItem, SearchTrendingRankingData,
    SearchTrendingRankingItem, SearchTrendingRankingParams,
};
pub use client::SearchClient;
pub use result::{
    Article, Bangumi, BiliUser, LiveData, LiveRoom, LiveUser, Movie, SearchData, Video,
};

pub use search_params::{
    CategoryId, Duration, OrderSort, SearchArticleParams, SearchBangumiParams,
    SearchBiliUserParams, SearchLiveParams, SearchLiveRoomParams, SearchLiveUserParams,
    SearchMovieParams, SearchOrder, SearchVideoParams, UserType,
};
pub use suggest_api::{SearchSuggestApiData, SearchSuggestApiItem, SearchSuggestApiResult};
