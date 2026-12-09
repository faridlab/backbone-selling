use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::QuotationStatus;

/// Strongly-typed ID for `Quotation`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QuotationId(pub Uuid);

impl QuotationId {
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

impl std::fmt::Display for QuotationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for QuotationId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for QuotationId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<QuotationId> for Uuid {
    fn from(id: QuotationId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for QuotationId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for QuotationId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quotation {
    pub id: Uuid,
    pub quotation_number: String,
    pub branch_id: Option<Uuid>,
    pub customer_id: Uuid,
    pub status: QuotationStatus,
    pub quotation_date: NaiveDate,
    pub valid_until: Option<NaiveDate>,
    pub currency: String,
    pub subtotal: Decimal,
    pub tax_rate: Decimal,
    pub tax_amount: Decimal,
    pub total: Decimal,
    pub notes: Option<String>,
    pub opportunity_id: Option<Uuid>,
    pub status_reason: Option<String>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl Quotation {
    /// Create a builder for `Quotation`
    #[must_use]
    pub fn builder() -> QuotationBuilder {
        <QuotationBuilder as Default>::default()
    }

    /// Create a new `Quotation` with required fields
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "one parameter per required column; use builder() for a wide entity"
    )]
    pub fn new(
        quotation_number: String,
        customer_id: Uuid,
        status: QuotationStatus,
        quotation_date: NaiveDate,
        currency: String,
        subtotal: Decimal,
        tax_rate: Decimal,
        tax_amount: Decimal,
        total: Decimal,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            quotation_number,
            branch_id: None,
            customer_id,
            status,
            quotation_date,
            valid_until: None,
            currency,
            subtotal,
            tax_rate,
            tax_amount,
            total,
            notes: None,
            opportunity_id: None,
            status_reason: None,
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
    pub fn typed_id(&self) -> QuotationId {
        QuotationId(self.id)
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

    /// Get the current status
    #[must_use]
    pub fn status(&self) -> &QuotationStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `branch_id` field (chainable)
    #[must_use]
    pub fn with_branch_id(mut self, value: Uuid) -> Self {
        self.branch_id = Some(value);
        self
    }

    /// Set the `valid_until` field (chainable)
    #[must_use]
    pub fn with_valid_until(mut self, value: NaiveDate) -> Self {
        self.valid_until = Some(value);
        self
    }

    /// Set the `notes` field (chainable)
    #[must_use]
    pub fn with_notes(mut self, value: String) -> Self {
        self.notes = Some(value);
        self
    }

    /// Set the `opportunity_id` field (chainable)
    #[must_use]
    pub fn with_opportunity_id(mut self, value: Uuid) -> Self {
        self.opportunity_id = Some(value);
        self
    }

    /// Set the `status_reason` field (chainable)
    #[must_use]
    pub fn with_status_reason(mut self, value: String) -> Self {
        self.status_reason = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "quotation_number" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.quotation_number = v;
                    }
                }
                "branch_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.branch_id = v;
                    }
                }
                "customer_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.customer_id = v;
                    }
                }
                "status" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.status = v;
                    }
                }
                "quotation_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.quotation_date = v;
                    }
                }
                "valid_until" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.valid_until = v;
                    }
                }
                "currency" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.currency = v;
                    }
                }
                "subtotal" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.subtotal = v;
                    }
                }
                "tax_rate" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.tax_rate = v;
                    }
                }
                "tax_amount" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.tax_amount = v;
                    }
                }
                "total" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.total = v;
                    }
                }
                "notes" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.notes = v;
                    }
                }
                "opportunity_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.opportunity_id = v;
                    }
                }
                "status_reason" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.status_reason = v;
                    }
                }
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for Quotation {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "Quotation"
    }
}

impl backbone_core::PersistentEntity for Quotation {
    fn state_fields() -> &'static [&'static str] {
        &["status"]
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

impl backbone_orm::EntityRepoMeta for Quotation {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("branch_id".to_string(), "uuid".to_string());
        m.insert("customer_id".to_string(), "uuid".to_string());
        m.insert("opportunity_id".to_string(), "uuid".to_string());
        m.insert("status".to_string(), "quotation_status".to_string());
        m.insert("quotation_date".to_string(), "date".to_string());
        m.insert("valid_until".to_string(), "date".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["quotation_number", "currency"]
    }
}

/// Builder for the `Quotation` entity
///
/// Provides a fluent API for constructing `Quotation` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct QuotationBuilder {
    quotation_number: Option<String>,
    branch_id: Option<Uuid>,
    customer_id: Option<Uuid>,
    status: Option<QuotationStatus>,
    quotation_date: Option<NaiveDate>,
    valid_until: Option<NaiveDate>,
    currency: Option<String>,
    subtotal: Option<Decimal>,
    tax_rate: Option<Decimal>,
    tax_amount: Option<Decimal>,
    total: Option<Decimal>,
    notes: Option<String>,
    opportunity_id: Option<Uuid>,
    status_reason: Option<String>,
}

impl QuotationBuilder {
    /// Set the `quotation_number` field (required)
    #[must_use]
    pub fn quotation_number(mut self, value: String) -> Self {
        self.quotation_number = Some(value);
        self
    }

    /// Set the `branch_id` field (optional)
    #[must_use]
    pub fn branch_id(mut self, value: Uuid) -> Self {
        self.branch_id = Some(value);
        self
    }

    /// Set the `customer_id` field (required)
    #[must_use]
    pub fn customer_id(mut self, value: Uuid) -> Self {
        self.customer_id = Some(value);
        self
    }

    /// Set the `status` field (default: `QuotationStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: QuotationStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Set the `quotation_date` field (required)
    #[must_use]
    pub fn quotation_date(mut self, value: NaiveDate) -> Self {
        self.quotation_date = Some(value);
        self
    }

    /// Set the `valid_until` field (optional)
    #[must_use]
    pub fn valid_until(mut self, value: NaiveDate) -> Self {
        self.valid_until = Some(value);
        self
    }

    /// Set the `currency` field (default: `"IDR".to_string()`)
    #[must_use]
    pub fn currency(mut self, value: String) -> Self {
        self.currency = Some(value);
        self
    }

    /// Set the `subtotal` field (default: `Decimal::from(0)`)
    #[must_use]
    pub fn subtotal(mut self, value: Decimal) -> Self {
        self.subtotal = Some(value);
        self
    }

    /// Set the `tax_rate` field (default: `Decimal::from(0)`)
    #[must_use]
    pub fn tax_rate(mut self, value: Decimal) -> Self {
        self.tax_rate = Some(value);
        self
    }

    /// Set the `tax_amount` field (default: `Decimal::from(0)`)
    #[must_use]
    pub fn tax_amount(mut self, value: Decimal) -> Self {
        self.tax_amount = Some(value);
        self
    }

    /// Set the `total` field (default: `Decimal::from(0)`)
    #[must_use]
    pub fn total(mut self, value: Decimal) -> Self {
        self.total = Some(value);
        self
    }

    /// Set the `notes` field (optional)
    #[must_use]
    pub fn notes(mut self, value: String) -> Self {
        self.notes = Some(value);
        self
    }

    /// Set the `opportunity_id` field (optional)
    #[must_use]
    pub fn opportunity_id(mut self, value: Uuid) -> Self {
        self.opportunity_id = Some(value);
        self
    }

    /// Set the `status_reason` field (optional)
    #[must_use]
    pub fn status_reason(mut self, value: String) -> Self {
        self.status_reason = Some(value);
        self
    }

    /// Build the `Quotation` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<Quotation, String> {
        let quotation_number = self
            .quotation_number
            .ok_or_else(|| "quotation_number is required".to_string())?;
        let customer_id = self
            .customer_id
            .ok_or_else(|| "customer_id is required".to_string())?;
        let quotation_date = self
            .quotation_date
            .ok_or_else(|| "quotation_date is required".to_string())?;

        Ok(Quotation {
            id: Uuid::new_v4(),
            quotation_number,
            branch_id: self.branch_id,
            customer_id,
            status: self.status.unwrap_or_default(),
            quotation_date,
            valid_until: self.valid_until,
            currency: self.currency.unwrap_or("IDR".to_string()),
            subtotal: self.subtotal.unwrap_or(Decimal::from(0)),
            tax_rate: self.tax_rate.unwrap_or(Decimal::from(0)),
            tax_amount: self.tax_amount.unwrap_or(Decimal::from(0)),
            total: self.total.unwrap_or(Decimal::from(0)),
            notes: self.notes,
            opportunity_id: self.opportunity_id,
            status_reason: self.status_reason,
            metadata: AuditMetadata::default(),
        })
    }
}
