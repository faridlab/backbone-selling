use super::AuditMetadata;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed ID for `SalesPersonAllocation`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SalesPersonAllocationId(pub Uuid);

impl SalesPersonAllocationId {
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

impl std::fmt::Display for SalesPersonAllocationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for SalesPersonAllocationId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for SalesPersonAllocationId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<SalesPersonAllocationId> for Uuid {
    fn from(id: SalesPersonAllocationId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for SalesPersonAllocationId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for SalesPersonAllocationId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesPersonAllocation {
    pub id: Uuid,
    pub order_id: Uuid,
    pub sales_person_id: Uuid,
    pub sales_team_id: Option<Uuid>,
    pub allocated_pct: Decimal,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl SalesPersonAllocation {
    /// Create a builder for `SalesPersonAllocation`
    #[must_use]
    pub fn builder() -> SalesPersonAllocationBuilder {
        <SalesPersonAllocationBuilder as Default>::default()
    }

    /// Create a new `SalesPersonAllocation` with required fields
    #[must_use]
    pub fn new(order_id: Uuid, sales_person_id: Uuid, allocated_pct: Decimal) -> Self {
        Self {
            id: Uuid::new_v4(),
            order_id,
            sales_person_id,
            sales_team_id: None,
            allocated_pct,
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
    pub fn typed_id(&self) -> SalesPersonAllocationId {
        SalesPersonAllocationId(self.id)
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

    /// Set the `sales_team_id` field (chainable)
    #[must_use]
    pub fn with_sales_team_id(mut self, value: Uuid) -> Self {
        self.sales_team_id = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "order_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.order_id = v;
                    }
                }
                "sales_person_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.sales_person_id = v;
                    }
                }
                "sales_team_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.sales_team_id = v;
                    }
                }
                "allocated_pct" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.allocated_pct = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for SalesPersonAllocation {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "SalesPersonAllocation"
    }
}

impl backbone_core::PersistentEntity for SalesPersonAllocation {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("order_id", "selling.sales_orders", "id"),
            backbone_core::Reference::new("sales_team_id", "selling.sales_teams", "id"),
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

impl backbone_orm::EntityRepoMeta for SalesPersonAllocation {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("order_id".to_string(), "uuid".to_string());
        m.insert("sales_person_id".to_string(), "uuid".to_string());
        m.insert("sales_team_id".to_string(), "uuid".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("order", "sales_orders", "orderId"),
            ("salesTeam", "sales_teams", "salesTeamId"),
        ]
    }
}

/// Builder for the `SalesPersonAllocation` entity
///
/// Provides a fluent API for constructing `SalesPersonAllocation` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct SalesPersonAllocationBuilder {
    order_id: Option<Uuid>,
    sales_person_id: Option<Uuid>,
    sales_team_id: Option<Uuid>,
    allocated_pct: Option<Decimal>,
}

impl SalesPersonAllocationBuilder {
    /// Set the `order_id` field (required)
    #[must_use]
    pub fn order_id(mut self, value: Uuid) -> Self {
        self.order_id = Some(value);
        self
    }

    /// Set the `sales_person_id` field (required)
    #[must_use]
    pub fn sales_person_id(mut self, value: Uuid) -> Self {
        self.sales_person_id = Some(value);
        self
    }

    /// Set the `sales_team_id` field (optional)
    #[must_use]
    pub fn sales_team_id(mut self, value: Uuid) -> Self {
        self.sales_team_id = Some(value);
        self
    }

    /// Set the `allocated_pct` field (required)
    #[must_use]
    pub fn allocated_pct(mut self, value: Decimal) -> Self {
        self.allocated_pct = Some(value);
        self
    }

    /// Build the `SalesPersonAllocation` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<SalesPersonAllocation, String> {
        let order_id = self
            .order_id
            .ok_or_else(|| "order_id is required".to_string())?;
        let sales_person_id = self
            .sales_person_id
            .ok_or_else(|| "sales_person_id is required".to_string())?;
        let allocated_pct = self
            .allocated_pct
            .ok_or_else(|| "allocated_pct is required".to_string())?;

        Ok(SalesPersonAllocation {
            id: Uuid::new_v4(),
            order_id,
            sales_person_id,
            sales_team_id: self.sales_team_id,
            allocated_pct,
            metadata: AuditMetadata::default(),
        })
    }
}
