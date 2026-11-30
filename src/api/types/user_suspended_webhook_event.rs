pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserSuspendedWebhookEvent {
    /// ID of the moderation or user action that produced the event.
    #[serde(default)]
    pub id: String,
    /// Stable webhook ID for deduplication across deliveries.
    #[serde(rename = "eventId")]
    #[serde(default)]
    pub event_id: String,
    pub event: UserSuspendedWebhookEventEvent,
    /// Unix timestamp in milliseconds.
    #[serde(default)]
    pub timestamp: String,
    pub payload: WebhookUserPayload,
    /// True for a synthetic test event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test: Option<bool>,
}

impl UserSuspendedWebhookEvent {
    pub fn builder() -> UserSuspendedWebhookEventBuilder {
        <UserSuspendedWebhookEventBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UserSuspendedWebhookEventBuilder {
    id: Option<String>,
    event_id: Option<String>,
    event: Option<UserSuspendedWebhookEventEvent>,
    timestamp: Option<String>,
    payload: Option<WebhookUserPayload>,
    test: Option<bool>,
}

impl UserSuspendedWebhookEventBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn event_id(mut self, value: impl Into<String>) -> Self {
        self.event_id = Some(value.into());
        self
    }

    pub fn event(mut self, value: UserSuspendedWebhookEventEvent) -> Self {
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

    /// Consumes the builder and constructs a [`UserSuspendedWebhookEvent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](UserSuspendedWebhookEventBuilder::id)
    /// - [`event_id`](UserSuspendedWebhookEventBuilder::event_id)
    /// - [`event`](UserSuspendedWebhookEventBuilder::event)
    /// - [`timestamp`](UserSuspendedWebhookEventBuilder::timestamp)
    /// - [`payload`](UserSuspendedWebhookEventBuilder::payload)
    pub fn build(self) -> Result<UserSuspendedWebhookEvent, BuildError> {
        Ok(UserSuspendedWebhookEvent {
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
