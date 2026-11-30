pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RecordCompliantWebhookEvent {
    /// ID of the moderation or user action that produced the event.
    #[serde(default)]
    pub id: String,
    /// Stable webhook ID for deduplication across deliveries.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
    pub event: RecordCompliantWebhookEventEvent,
    /// Unix timestamp in milliseconds.
    #[serde(default)]
    pub timestamp: String,
    pub payload: WebhookRecordPayload,
    /// True for a synthetic test event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<bool>,
}

impl RecordCompliantWebhookEvent {
    pub fn builder() -> RecordCompliantWebhookEventBuilder {
        <RecordCompliantWebhookEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecordCompliantWebhookEventBuilder {
    id: Option<String>,
    event_id: Option<String>,
    event: Option<RecordCompliantWebhookEventEvent>,
    timestamp: Option<String>,
    payload: Option<WebhookRecordPayload>,
    test: Option<bool>,
}

impl RecordCompliantWebhookEventBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: RecordCompliantWebhookEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`RecordCompliantWebhookEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](RecordCompliantWebhookEventBuilder::id)
    /// - [`event_id`](RecordCompliantWebhookEventBuilder::event_id)
    /// - [`event`](RecordCompliantWebhookEventBuilder::event)
    /// - [`timestamp`](RecordCompliantWebhookEventBuilder::timestamp)
    /// - [`payload`](RecordCompliantWebhookEventBuilder::payload)
    pub fn build(self) -> Result<RecordCompliantWebhookEvent, BuildError> {
        Ok(RecordCompliantWebhookEvent {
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
