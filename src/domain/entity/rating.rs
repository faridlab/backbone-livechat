use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::LivechatRatedPersona;

/// Strongly-typed ID for `Rating`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RatingId(pub Uuid);

impl RatingId {
    #[must_use]
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
    #[must_use]
    pub fn generate() -> Self {
        Self(Uuid::new_v4())
    }
    #[must_use]
    pub fn into_inner(self) -> Uuid {
        self.0
    }
}

impl std::fmt::Display for RatingId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for RatingId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for RatingId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<RatingId> for Uuid {
    fn from(id: RatingId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for RatingId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for RatingId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rating {
    pub id: Uuid,
    pub session_id: Uuid,
    pub value: i32,
    pub rated_persona: LivechatRatedPersona,
    pub operator_user_id: Option<Uuid>,
    pub chatbot_script_id: Option<Uuid>,
    pub comment: Option<String>,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl Rating {
    /// Create a builder for `Rating`
    #[must_use]
    pub fn builder() -> RatingBuilder {
        <RatingBuilder as Default>::default()
    }

    /// Create a new `Rating` with required fields
    ///
    /// `now` stamps its creation and update times.
    #[must_use]
    pub fn new(
        session_id: Uuid,
        value: i32,
        rated_persona: LivechatRatedPersona,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            session_id,
            value,
            rated_persona,
            operator_user_id: None,
            chatbot_script_id: None,
            comment: None,
            created_at: now,
            metadata: AuditMetadata::default(),
        }
    }

    /// Get the entity's unique identifier
    #[must_use]
    pub fn id(&self) -> &Uuid {
        &self.id
    }

    /// Get a strongly-typed ID for this entity
    #[must_use]
    pub fn typed_id(&self) -> RatingId {
        RatingId(self.id)
    }

    /// Get when this entity was created
    #[must_use]
    pub fn created_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.created_at.as_ref()
    }

    /// Get when this entity was last updated
    #[must_use]
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.updated_at.as_ref()
    }

    /// Check if this entity is soft deleted
    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.metadata.deleted_at.is_some()
    }

    /// Check if this entity is active (not deleted)
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.metadata.deleted_at.is_none()
    }

    /// Get when this entity was deleted
    #[must_use]
    pub fn deleted_at(&self) -> Option<&DateTime<Utc>> {
        self.metadata.deleted_at.as_ref()
    }

    /// Get who created this entity
    #[must_use]
    pub fn created_by(&self) -> Option<&Uuid> {
        self.metadata.created_by.as_ref()
    }

    /// Get who last updated this entity
    #[must_use]
    pub fn updated_by(&self) -> Option<&Uuid> {
        self.metadata.updated_by.as_ref()
    }

    /// Get who deleted this entity
    #[must_use]
    pub fn deleted_by(&self) -> Option<&Uuid> {
        self.metadata.deleted_by.as_ref()
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `operator_user_id` field (chainable)
    #[must_use]
    pub fn with_operator_user_id(mut self, value: Uuid) -> Self {
        self.operator_user_id = Some(value);
        self
    }

    /// Set the `chatbot_script_id` field (chainable)
    #[must_use]
    pub fn with_chatbot_script_id(mut self, value: Uuid) -> Self {
        self.chatbot_script_id = Some(value);
        self
    }

    /// Set the `comment` field (chainable)
    #[must_use]
    pub fn with_comment(mut self, value: String) -> Self {
        self.comment = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "session_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.session_id = v;
                    }
                }
                "value" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.value = v;
                    }
                }
                "rated_persona" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.rated_persona = v;
                    }
                }
                "operator_user_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.operator_user_id = v;
                    }
                }
                "chatbot_script_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.chatbot_script_id = v;
                    }
                }
                "comment" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.comment = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for Rating {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "Rating"
    }
}

impl backbone_core::PersistentEntity for Rating {
    fn write_protected_fields() -> &'static [&'static str] {
        &["created_at"]
    }
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "session_id",
            "livechat.sessions",
            "id",
        )];
        REFERENCES
    }
    fn entity_id(&self) -> String {
        self.id.to_string()
    }
    fn set_entity_id(&mut self, id: String) {
        if let Ok(key) = uuid::Uuid::parse_str(&id) {
            self.id = key;
        }
    }
    fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.created_at
    }
    fn set_created_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.created_at = Some(ts);
    }
    fn updated_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.updated_at
    }
    fn set_updated_at(&mut self, ts: chrono::DateTime<chrono::Utc>) {
        self.metadata.updated_at = Some(ts);
    }
    fn deleted_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.metadata.deleted_at
    }
    fn set_deleted_at(&mut self, ts: Option<chrono::DateTime<chrono::Utc>>) {
        self.metadata.deleted_at = ts;
    }
}

impl backbone_orm::EntityRepoMeta for Rating {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("session_id".to_string(), "uuid".to_string());
        m.insert("operator_user_id".to_string(), "uuid".to_string());
        m.insert("chatbot_script_id".to_string(), "uuid".to_string());
        m.insert(
            "rated_persona".to_string(),
            "livechat_rated_persona".to_string(),
        );
        m.insert("created_at".to_string(), "timestamptz".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("session", "sessions", "sessionId")]
    }
}

/// Builder for the `Rating` entity
///
/// Provides a fluent API for constructing `Rating` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct RatingBuilder {
    session_id: Option<Uuid>,
    value: Option<i32>,
    rated_persona: Option<LivechatRatedPersona>,
    operator_user_id: Option<Uuid>,
    chatbot_script_id: Option<Uuid>,
    comment: Option<String>,
}

impl RatingBuilder {
    /// Set the `session_id` field (required)
    #[must_use]
    pub fn session_id(mut self, value: Uuid) -> Self {
        self.session_id = Some(value);
        self
    }

    /// Set the `value` field (required)
    #[must_use]
    pub fn value(mut self, value: i32) -> Self {
        self.value = Some(value);
        self
    }

    /// Set the `rated_persona` field (default: `LivechatRatedPersona::default()`)
    #[must_use]
    pub fn rated_persona(mut self, value: LivechatRatedPersona) -> Self {
        self.rated_persona = Some(value);
        self
    }

    /// Set the `operator_user_id` field (optional)
    #[must_use]
    pub fn operator_user_id(mut self, value: Uuid) -> Self {
        self.operator_user_id = Some(value);
        self
    }

    /// Set the `chatbot_script_id` field (optional)
    #[must_use]
    pub fn chatbot_script_id(mut self, value: Uuid) -> Self {
        self.chatbot_script_id = Some(value);
        self
    }

    /// Set the `comment` field (optional)
    #[must_use]
    pub fn comment(mut self, value: String) -> Self {
        self.comment = Some(value);
        self
    }

    /// Build the `Rating` entity
    ///
    /// `now` fills the time defaults no setter gave.
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build_at(self, now: DateTime<Utc>) -> Result<Rating, String> {
        let session_id = self
            .session_id
            .ok_or_else(|| "session_id is required".to_string())?;
        let value = self.value.ok_or_else(|| "value is required".to_string())?;

        Ok(Rating {
            id: Uuid::new_v4(),
            session_id,
            value,
            rated_persona: self.rated_persona.unwrap_or_default(),
            operator_user_id: self.operator_user_id,
            chatbot_script_id: self.chatbot_script_id,
            comment: self.comment,
            created_at: now,
            metadata: AuditMetadata::default(),
        })
    }
}
