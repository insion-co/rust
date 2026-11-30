pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RecordFlaggedWebhookEventEvent {
    #[serde(rename = "record.flagged")]
    RecordFlagged,
}
impl fmt::Display for RecordFlaggedWebhookEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RecordFlagged => "record.flagged",
        };
        write!(f, "{}", s)
    }
}
