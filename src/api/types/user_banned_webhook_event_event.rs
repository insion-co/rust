pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UserBannedWebhookEventEvent {
    #[serde(rename = "user.banned")]
    UserBanned,
}
impl fmt::Display for UserBannedWebhookEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserBanned => "user.banned",
        };
        write!(f, "{}", s)
    }
}
