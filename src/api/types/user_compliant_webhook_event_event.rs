pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UserCompliantWebhookEventEvent {
    #[serde(rename = "user.compliant")]
    UserCompliant,
}
impl fmt::Display for UserCompliantWebhookEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserCompliant => "user.compliant",
        };
        write!(f, "{}", s)
    }
}
