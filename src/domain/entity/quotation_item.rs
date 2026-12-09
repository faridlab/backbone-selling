use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::InvoicePolicy;

/// Strongly-typed ID for `QuotationItem`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QuotationItemId(pub Uuid);

impl QuotationItemId {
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

impl std::fmt::Display for QuotationItemId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for QuotationItemId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for QuotationItemId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<QuotationItemId> for Uuid {
    fn from(id: QuotationItemId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for QuotationItemId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for QuotationItemId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotationItem {
    pub id: Uuid,
    pub quotation_id: Uuid,
    pub item_id: Uuid,
    pub description: Option<String>,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub line_discount: Decimal,
    pub line_amount: Decimal,
    pub invoice_policy: InvoicePolicy,
    pub is_downpayment: bool,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl QuotationItem {
    /// Create a builder for `QuotationItem`
    #[must_use]
    pub fn builder() -> QuotationItemBuilder {
        <QuotationItemBuilder as Default>::default()
    }

    /// Create a new `QuotationItem` with required fields
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "one parameter per required column; use builder() for a wide entity"
    )]
    pub fn new(
        quotation_id: Uuid,
        item_id: Uuid,
        quantity: Decimal,
        unit_price: Decimal,
        line_discount: Decimal,
        line_amount: Decimal,
        invoice_policy: InvoicePolicy,
        is_downpayment: bool,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            quotation_id,
            item_id,
            description: None,
            quantity,
            unit_price,
            line_discount,
            line_amount,
            invoice_policy,
            is_downpayment,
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
    pub fn typed_id(&self) -> QuotationItemId {
        QuotationItemId(self.id)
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

    /// Set the `description` field (chainable)
    #[must_use]
    pub fn with_description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "quotation_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.quotation_id = v;
                    }
                }
                "item_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.item_id = v;
                    }
                }
                "description" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.description = v;
                    }
                }
                "quantity" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.quantity = v;
                    }
                }
                "unit_price" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.unit_price = v;
                    }
                }
                "line_discount" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.line_discount = v;
                    }
                }
                "line_amount" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.line_amount = v;
                    }
                }
                "invoice_policy" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.invoice_policy = v;
                    }
                }
                "is_downpayment" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.is_downpayment = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for QuotationItem {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "QuotationItem"
    }
}

impl backbone_core::PersistentEntity for QuotationItem {
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[backbone_core::Reference::new(
            "quotation_id",
            "selling.quotations",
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

impl backbone_orm::EntityRepoMeta for QuotationItem {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("quotation_id".to_string(), "uuid".to_string());
        m.insert("item_id".to_string(), "uuid".to_string());
        m.insert("invoice_policy".to_string(), "invoice_policy".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &[]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[("quotation", "quotations", "quotationId")]
    }
}

/// Builder for the `QuotationItem` entity
///
/// Provides a fluent API for constructing `QuotationItem` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct QuotationItemBuilder {
    quotation_id: Option<Uuid>,
    item_id: Option<Uuid>,
    description: Option<String>,
    quantity: Option<Decimal>,
    unit_price: Option<Decimal>,
    line_discount: Option<Decimal>,
    line_amount: Option<Decimal>,
    invoice_policy: Option<InvoicePolicy>,
    is_downpayment: Option<bool>,
}

impl QuotationItemBuilder {
    /// Set the `quotation_id` field (required)
    #[must_use]
    pub fn quotation_id(mut self, value: Uuid) -> Self {
        self.quotation_id = Some(value);
        self
    }

    /// Set the `item_id` field (required)
    #[must_use]
    pub fn item_id(mut self, value: Uuid) -> Self {
        self.item_id = Some(value);
        self
    }

    /// Set the `description` field (optional)
    #[must_use]
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    /// Set the `quantity` field (required)
    #[must_use]
    pub fn quantity(mut self, value: Decimal) -> Self {
        self.quantity = Some(value);
        self
    }

    /// Set the `unit_price` field (required)
    #[must_use]
    pub fn unit_price(mut self, value: Decimal) -> Self {
        self.unit_price = Some(value);
        self
    }

    /// Set the `line_discount` field (default: `Decimal::from(0)`)
    #[must_use]
    pub fn line_discount(mut self, value: Decimal) -> Self {
        self.line_discount = Some(value);
        self
    }

    /// Set the `line_amount` field (default: `Decimal::from(0)`)
    #[must_use]
    pub fn line_amount(mut self, value: Decimal) -> Self {
        self.line_amount = Some(value);
        self
    }

    /// Set the `invoice_policy` field (default: `InvoicePolicy::default()`)
    #[must_use]
    pub fn invoice_policy(mut self, value: InvoicePolicy) -> Self {
        self.invoice_policy = Some(value);
        self
    }

    /// Set the `is_downpayment` field (default: `false`)
    #[must_use]
    pub fn is_downpayment(mut self, value: bool) -> Self {
        self.is_downpayment = Some(value);
        self
    }

    /// Build the `QuotationItem` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<QuotationItem, String> {
        let quotation_id = self
            .quotation_id
            .ok_or_else(|| "quotation_id is required".to_string())?;
        let item_id = self
            .item_id
            .ok_or_else(|| "item_id is required".to_string())?;
        let quantity = self
            .quantity
            .ok_or_else(|| "quantity is required".to_string())?;
        let unit_price = self
            .unit_price
            .ok_or_else(|| "unit_price is required".to_string())?;

        Ok(QuotationItem {
            id: Uuid::new_v4(),
            quotation_id,
            item_id,
            description: self.description,
            quantity,
            unit_price,
            line_discount: self.line_discount.unwrap_or(Decimal::from(0)),
            line_amount: self.line_amount.unwrap_or(Decimal::from(0)),
            invoice_policy: self.invoice_policy.unwrap_or_default(),
            is_downpayment: self.is_downpayment.unwrap_or(false),
            metadata: AuditMetadata::default(),
        })
    }
}
