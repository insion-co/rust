pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WebhookRecordUser {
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
    pub status: Option<WebhookRecordUserStatus>,
    /// Unix timestamp in milliseconds.
    #[serde(rename = "statusUpdatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_updated_at: Option<String>,
}

impl WebhookRecordUser {
    pub fn builder() -> WebhookRecordUserBuilder {
        <WebhookRecordUserBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebhookRecordUserBuilder {
    id: Option<String>,
    client_id: Option<String>,
    client_url: Option<String>,
    protected: Option<bool>,
    metadata: Option<Metadata>,
    status: Option<WebhookRecordUserStatus>,
    status_updated_at: Option<String>,
}

impl WebhookRecordUserBuilder {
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

    pub fn status(mut self, value: WebhookRecordUserStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_updated_at(mut self, value: impl Into<String>) -> Self {
        self.status_updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebhookRecordUser`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebhookRecordUserBuilder::id)
    /// - [`client_id`](WebhookRecordUserBuilder::client_id)
    /// - [`protected`](WebhookRecordUserBuilder::protected)
    pub fn build(self) -> Result<WebhookRecordUser, BuildError> {
        Ok(WebhookRecordUser {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            client_url: self.client_url,
            protected: self
                .protected
                .ok_or_else(|| BuildError::missing_field("protected"))?,
            metadata: self.metadata,
            status: self.status,
            status_updated_at: self.status_updated_at,
        })
    }
}
