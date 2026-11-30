pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RecordCompliantWebhookEventEvent {
    #[serde(rename = "record.compliant")]
    RecordCompliant,
}
impl fmt::Display for RecordCompliantWebhookEventEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RecordCompliant => "record.compliant",
        };
        write!(f, "{}", s)
    }
}
