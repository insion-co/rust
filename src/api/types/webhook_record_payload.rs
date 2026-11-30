pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookRecordPayload {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "clientId")]
    #[serde(default)]
    pub client_id: String,
    #[serde(rename = "clientUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_url: Option<String>,
    #[serde(default)]
    pub protected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub entity: String,
    pub status: WebhookRecordPayloadStatus,
    /// Unix timestamp in milliseconds.
    #[serde(rename = "statusUpdatedAt")]
    #[serde(default)]
    pub status_updated_at: String,
    #[serde(rename = "statusUpdatedVia")]
    #[serde(default)]
    pub status_updated_via: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<WebhookRecordUser>,
}

impl WebhookRecordPayload {
    pub fn builder() -> WebhookRecordPayloadBuilder {
        <WebhookRecordPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookRecordPayloadBuilder {
    id: Option<String>,
    client_id: Option<String>,
    client_url: Option<String>,
    protected: Option<bool>,
    metadata: Option<Metadata>,
    name: Option<String>,
    entity: Option<String>,
    status: Option<WebhookRecordPayloadStatus>,
    status_updated_at: Option<String>,
    status_updated_via: Option<String>,
    user: Option<WebhookRecordUser>,
}

impl WebhookRecordPayloadBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn client_url(mut self, value: impl Into<String>) -> Self {
        self.client_url = Some(value.into());
        self
    }

    pub fn protected(mut self, value: bool) -> Self {
        self.protected = Some(value);
        self
    }

    pub fn metadata(mut self, value: Metadata) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn entity(mut self, value: impl Into<String>) -> Self {
        self.entity = Some(value.into());
        self
    }

    pub fn status(mut self, value: WebhookRecordPayloadStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_updated_at(mut self, value: impl Into<String>) -> Self {
        self.status_updated_at = Some(value.into());
        self
    }

    pub fn status_updated_via(mut self, value: impl Into<String>) -> Self {
        self.status_updated_via = Some(value.into());
        self
    }

    pub fn user(mut self, value: WebhookRecordUser) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebhookRecordPayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookRecordPayloadBuilder::id)
    /// - [`client_id`](WebhookRecordPayloadBuilder::client_id)
    /// - [`protected`](WebhookRecordPayloadBuilder::protected)
    /// - [`entity`](WebhookRecordPayloadBuilder::entity)
    /// - [`status`](WebhookRecordPayloadBuilder::status)
    /// - [`status_updated_at`](WebhookRecordPayloadBuilder::status_updated_at)
    /// - [`status_updated_via`](WebhookRecordPayloadBuilder::status_updated_via)
    pub fn build(self) -> Result<WebhookRecordPayload, BuildError> {
        Ok(WebhookRecordPayload {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            client_url: self.client_url,
            protected: self
                .protected
                .ok_or_else(|| BuildError::missing_field("protected"))?,
            metadata: self.metadata,
            name: self.name,
            entity: self
                .entity
                .ok_or_else(|| BuildError::missing_field("entity"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            status_updated_at: self
                .status_updated_at
                .ok_or_else(|| BuildError::missing_field("status_updated_at"))?,
            status_updated_via: self
                .status_updated_via
                .ok_or_else(|| BuildError::missing_field("status_updated_via"))?,
            user: self.user,
        })
    }
}
