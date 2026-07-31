//! 课堂
//!
//! 示例 [https://www.bilibili.com/cheese/play/ss556](https://www.bilibili.com/cheese/play/ss556)
pub mod client;
pub mod fav;
pub mod info;
pub mod params;
pub mod videostream_url;

pub use client::CheeseClient;
pub use fav::{CheeseFavList, CheeseFavListParams, CheeseFavMutationParams, CheeseSpaceParams};
pub use params::{CheeseEpListParams, CheeseInfoId, CheeseInfoParams, CheeseVideoStreamParams};
