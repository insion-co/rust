pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecordFlaggedWebhookEvent {
    /// ID of the moderation or user action that produced the event.
    #[serde(default)]
    pub id: String,
    /// Stable webhook ID for deduplication across deliveries.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
    pub event: RecordFlaggedWebhookEventEvent,
    /// Unix timestamp in milliseconds.
    #[serde(default)]
    pub timestamp: String,
    pub payload: WebhookRecordPayload,
    /// True for a synthetic test event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<bool>,
}

impl RecordFlaggedWebhookEvent {
    pub fn builder() -> RecordFlaggedWebhookEventBuilder {
        <RecordFlaggedWebhookEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecordFlaggedWebhookEventBuilder {
    id: Option<String>,
    event_id: Option<String>,
    event: Option<RecordFlaggedWebhookEventEvent>,
    timestamp: Option<String>,
    payload: Option<WebhookRecordPayload>,
    test: Option<bool>,
}

impl RecordFlaggedWebhookEventBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: RecordFlaggedWebhookEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn timestamp(mut self, value: impl Into<String>) -> Self {
        self.timestamp = Some(value.into());
        self
    }

    pub fn payload(mut self, value: WebhookRecordPayload) -> Self {
        self.payload = Some(value);
        self
    }

    pub fn test(mut self, value: bool) -> Self {
        self.test = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecordFlaggedWebhookEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](RecordFlaggedWebhookEventBuilder::id)
    /// - [`event_id`](RecordFlaggedWebhookEventBuilder::event_id)
    /// - [`event`](RecordFlaggedWebhookEventBuilder::event)
    /// - [`timestamp`](RecordFlaggedWebhookEventBuilder::timestamp)
    /// - [`payload`](RecordFlaggedWebhookEventBuilder::payload)
    pub fn build(self) -> Result<RecordFlaggedWebhookEvent, BuildError> {
        Ok(RecordFlaggedWebhookEvent {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            event_id: self
                .event_id
                .ok_or_else(|| BuildError::missing_field("event_id"))?,
            event: self
                .event
                .ok_or_else(|| BuildError::missing_field("event"))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| BuildError::missing_field("timestamp"))?,
            payload: self
                .payload
                .ok_or_else(|| BuildError::missing_field("payload"))?,
            test: self.test,
        })
    }
}
