pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookUserPayload {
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
    pub status: WebhookUserPayloadStatus,
    /// Unix timestamp in milliseconds.
    #[serde(rename = "statusUpdatedAt")]
    #[serde(default)]
    pub status_updated_at: String,
    #[serde(rename = "statusUpdatedVia")]
    #[serde(default)]
    pub status_updated_via: String,
}

impl WebhookUserPayload {
    pub fn builder() -> WebhookUserPayloadBuilder {
        <WebhookUserPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookUserPayloadBuilder {
    id: Option<String>,
    client_id: Option<String>,
    client_url: Option<String>,
    protected: Option<bool>,
    metadata: Option<Metadata>,
    status: Option<WebhookUserPayloadStatus>,
    status_updated_at: Option<String>,
    status_updated_via: Option<String>,
}

impl WebhookUserPayloadBuilder {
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

    pub fn status(mut self, value: WebhookUserPayloadStatus) -> Self {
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

    /// Consumes the builder and constructs a [`WebhookUserPayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookUserPayloadBuilder::id)
    /// - [`client_id`](WebhookUserPayloadBuilder::client_id)
    /// - [`protected`](WebhookUserPayloadBuilder::protected)
    /// - [`status`](WebhookUserPayloadBuilder::status)
    /// - [`status_updated_at`](WebhookUserPayloadBuilder::status_updated_at)
    /// - [`status_updated_via`](WebhookUserPayloadBuilder::status_updated_via)
    pub fn build(self) -> Result<WebhookUserPayload, BuildError> {
        Ok(WebhookUserPayload {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            client_url: self.client_url,
            protected: self
                .protected
                .ok_or_else(|| BuildError::missing_field("protected"))?,
            metadata: self.metadata,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            status_updated_at: self
                .status_updated_at
                .ok_or_else(|| BuildError::missing_field("status_updated_at"))?,
            status_updated_via: self
                .status_updated_via
                .ok_or_else(|| BuildError::missing_field("status_updated_via"))?,
        })
    }
}
