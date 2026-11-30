pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserBannedWebhookEvent {
    /// ID of the moderation or user action that produced the event.
    #[serde(default)]
    pub id: String,
    /// Stable webhook ID for deduplication across deliveries.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
    pub event: UserBannedWebhookEventEvent,
    /// Unix timestamp in milliseconds.
    #[serde(default)]
    pub timestamp: String,
    pub payload: WebhookUserPayload,
    /// True for a synthetic test event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<bool>,
}

impl UserBannedWebhookEvent {
    pub fn builder() -> UserBannedWebhookEventBuilder {
        <UserBannedWebhookEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserBannedWebhookEventBuilder {
    id: Option<String>,
    event_id: Option<String>,
    event: Option<UserBannedWebhookEventEvent>,
    timestamp: Option<String>,
    payload: Option<WebhookUserPayload>,
    test: Option<bool>,
}

impl UserBannedWebhookEventBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: UserBannedWebhookEventEvent) -> Self {
        self.event = Some(value);
        self
    }

    pub fn timestamp(mut self, value: impl Into<String>) -> Self {
        self.timestamp = Some(value.into());
        self
    }

    pub fn payload(mut self, value: WebhookUserPayload) -> Self {
        self.payload = Some(value);
        self
    }

    pub fn test(mut self, value: bool) -> Self {
        self.test = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UserBannedWebhookEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UserBannedWebhookEventBuilder::id)
    /// - [`event_id`](UserBannedWebhookEventBuilder::event_id)
    /// - [`event`](UserBannedWebhookEventBuilder::event)
    /// - [`timestamp`](UserBannedWebhookEventBuilder::timestamp)
    /// - [`payload`](UserBannedWebhookEventBuilder::payload)
    pub fn build(self) -> Result<UserBannedWebhookEvent, BuildError> {
        Ok(UserBannedWebhookEvent {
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
