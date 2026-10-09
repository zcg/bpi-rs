//! 消息

mod client;
pub mod feed;
pub mod msg;
pub mod params;
pub mod private_msg;
pub mod private_msg_content;
pub mod session;
pub mod settings;

pub use client::MessageClient;
pub use feed::{
    MessageAtFeed, MessageFeedCursor, MessageFeedDeleteParams, MessageFeedKind, MessageFeedParams,
    MessageFeedUnread, MessageLikeDetailParams, MessageLikeFeed, MessageLikeGroup,
    MessageNoticeParams, MessageSysDeleteParams, MessageSysNotify, MessageSysNotifyParams,
};
pub use params::{
    MessageReplyFeedParams, MessageSingleUnreadParams, MessageUnreadCountParams, SingleUnreadType,
};
pub use private_msg::MessageSendParams;
pub use session::{
    ImReportParams, MessagePrivateMessage, MessageSession, MessageSessionListType,
    MessageSessionMessagesData, MessageSessionMessagesParams, MessageSessionsData,
    MessageSessionsParams, MsgDndParams, SessionPushParams, SessionTalkerParams, SessionTopAction,
};

#[cfg(test)]
mod private_contract_tests;
