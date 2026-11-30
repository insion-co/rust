pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UserSuspendedWebhookEventEvent {
    #[serde(rename = "user.suspended")]
    UserSuspended,
}
impl fmt::Display for UserSuspendedWebhookEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserSuspended => "user.suspended",
        };
        write!(f, "{}", s)
    }
}
