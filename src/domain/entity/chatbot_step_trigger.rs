use super::AuditMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed ID for `ChatbotStepTrigger`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChatbotStepTriggerId(pub Uuid);

impl ChatbotStepTriggerId {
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

impl std::fmt::Display for ChatbotStepTriggerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for ChatbotStepTriggerId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for ChatbotStepTriggerId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<ChatbotStepTriggerId> for Uuid {
    fn from(id: ChatbotStepTriggerId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for ChatbotStepTriggerId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for ChatbotStepTriggerId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatbotStepTrigger {
    pub id: Uuid,
    pub answer_id: Uuid,
    pub target_step_id: Uuid,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl ChatbotStepTrigger {
    /// Create a builder for `ChatbotStepTrigger`
    #[must_use]
    pub fn builder() -> ChatbotStepTriggerBuilder {
        <ChatbotStepTriggerBuilder as Default>::default()
    }

    /// Create a new `ChatbotStepTrigger` with required fields
    #[must_use]
    pub fn new(answer_id: Uuid, target_step_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            answer_id,
            target_step_id,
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
    pub fn typed_id(&self) -> ChatbotStepTriggerId {
        ChatbotStepTriggerId(self.id)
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
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "answer_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.answer_id = v;
                    }
                }
                "target_step_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.target_step_id = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for ChatbotStepTrigger {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "ChatbotStepTrigger"
    }
}

impl backbone_core::PersistentEntity for ChatbotStepTrigger {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("answer_id", "livechat.chatbot_answers", "id"),
            backbone_core::Reference::new("target_step_id", "livechat.chatbot_steps", "id"),
        ];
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

impl backbone_orm::EntityRepoMeta for ChatbotStepTrigger {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("answer_id".to_string(), "uuid".to_string());
        m.insert("target_step_id".to_string(), "uuid".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("answer", "chatbot_answers", "answerId"),
            ("targetStep", "chatbot_steps", "targetStepId"),
        ]
    }
}

/// Builder for the `ChatbotStepTrigger` entity
///
/// Provides a fluent API for constructing `ChatbotStepTrigger` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct ChatbotStepTriggerBuilder {
    answer_id: Option<Uuid>,
    target_step_id: Option<Uuid>,
}

impl ChatbotStepTriggerBuilder {
    /// Set the `answer_id` field (required)
    #[must_use]
    pub fn answer_id(mut self, value: Uuid) -> Self {
        self.answer_id = Some(value);
        self
    }

    /// Set the `target_step_id` field (required)
    #[must_use]
    pub fn target_step_id(mut self, value: Uuid) -> Self {
        self.target_step_id = Some(value);
        self
    }

    /// Build the `ChatbotStepTrigger` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<ChatbotStepTrigger, String> {
        let answer_id = self
            .answer_id
            .ok_or_else(|| "answer_id is required".to_string())?;
        let target_step_id = self
            .target_step_id
            .ok_or_else(|| "target_step_id is required".to_string())?;

        Ok(ChatbotStepTrigger {
            id: Uuid::new_v4(),
            answer_id,
            target_step_id,
            metadata: AuditMetadata::default(),
        })
    }
}
