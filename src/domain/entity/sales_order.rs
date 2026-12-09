use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::AuditMetadata;
use super::SalesOrderStatus;

/// Strongly-typed ID for `SalesOrder`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SalesOrderId(pub Uuid);

impl SalesOrderId {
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

impl std::fmt::Display for SalesOrderId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for SalesOrderId {
    type Err = uuid::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Uuid::parse_str(s)?))
    }
}

impl From<Uuid> for SalesOrderId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<SalesOrderId> for Uuid {
    fn from(id: SalesOrderId) -> Self {
        id.0
    }
}

impl AsRef<Uuid> for SalesOrderId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for SalesOrderId {
    type Target = Uuid;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrder {
    pub id: Uuid,
    pub order_number: String,
    pub quotation_id: Option<Uuid>,
    pub delivery_carrier_id: Option<Uuid>,
    pub tracking_ref: Option<String>,
    pub branch_id: Option<Uuid>,
    pub customer_id: Uuid,
    pub status: SalesOrderStatus,
    pub order_date: NaiveDate,
    pub delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub subtotal: Decimal,
    pub tax_rate: Decimal,
    pub tax_amount: Decimal,
    pub total: Decimal,
    pub notes: Option<String>,
    #[serde(default)]
    pub metadata: AuditMetadata,
}

impl SalesOrder {
    /// Create a builder for `SalesOrder`
    #[must_use]
    pub fn builder() -> SalesOrderBuilder {
        <SalesOrderBuilder as Default>::default()
    }

    /// Create a new `SalesOrder` with required fields
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        reason = "one parameter per required column; use builder() for a wide entity"
    )]
    pub fn new(
        order_number: String,
        customer_id: Uuid,
        status: SalesOrderStatus,
        order_date: NaiveDate,
        currency: String,
        subtotal: Decimal,
        tax_rate: Decimal,
        tax_amount: Decimal,
        total: Decimal,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            order_number,
            quotation_id: None,
            delivery_carrier_id: None,
            tracking_ref: None,
            branch_id: None,
            customer_id,
            status,
            order_date,
            delivery_date: None,
            currency,
            subtotal,
            tax_rate,
            tax_amount,
            total,
            notes: None,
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
    pub fn typed_id(&self) -> SalesOrderId {
        SalesOrderId(self.id)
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
    pub fn status(&self) -> &SalesOrderStatus {
        &self.status
    }

    // ==========================================================
    // Fluent Setters (with_* for optional fields)
    // ==========================================================

    /// Set the `quotation_id` field (chainable)
    #[must_use]
    pub fn with_quotation_id(mut self, value: Uuid) -> Self {
        self.quotation_id = Some(value);
        self
    }

    /// Set the `delivery_carrier_id` field (chainable)
    #[must_use]
    pub fn with_delivery_carrier_id(mut self, value: Uuid) -> Self {
        self.delivery_carrier_id = Some(value);
        self
    }

    /// Set the `tracking_ref` field (chainable)
    #[must_use]
    pub fn with_tracking_ref(mut self, value: String) -> Self {
        self.tracking_ref = Some(value);
        self
    }

    /// Set the `branch_id` field (chainable)
    #[must_use]
    pub fn with_branch_id(mut self, value: Uuid) -> Self {
        self.branch_id = Some(value);
        self
    }

    /// Set the `delivery_date` field (chainable)
    #[must_use]
    pub fn with_delivery_date(mut self, value: NaiveDate) -> Self {
        self.delivery_date = Some(value);
        self
    }

    /// Set the `notes` field (chainable)
    #[must_use]
    pub fn with_notes(mut self, value: String) -> Self {
        self.notes = Some(value);
        self
    }

    // ==========================================================
    // Partial Update
    // ==========================================================

    /// Apply partial updates from a map of field name to JSON value
    pub fn apply_patch(&mut self, fields: std::collections::HashMap<String, serde_json::Value>) {
        for (key, value) in fields {
            match key.as_str() {
                "order_number" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.order_number = v;
                    }
                }
                "quotation_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.quotation_id = v;
                    }
                }
                "delivery_carrier_id" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.delivery_carrier_id = v;
                    }
                }
                "tracking_ref" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.tracking_ref = v;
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
                "order_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.order_date = v;
                    }
                }
                "delivery_date" => {
                    if let Ok(v) = serde_json::from_value(value) {
                        self.delivery_date = v;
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
                _ => {} // ignore unknown fields
            }
        }
    }
}

impl super::Entity for SalesOrder {
    type Id = Uuid;

    fn entity_id(&self) -> &Self::Id {
        &self.id
    }

    fn entity_type() -> &'static str {
        "SalesOrder"
    }
}

impl backbone_core::PersistentEntity for SalesOrder {
    fn state_fields() -> &'static [&'static str] {
        &["status"]
    }
    fn references() -> &'static [backbone_core::Reference] {
        const REFERENCES: &[backbone_core::Reference] = &[
            backbone_core::Reference::new("quotation_id", "selling.quotations", "id"),
            backbone_core::Reference::new("delivery_carrier_id", "selling.delivery_carriers", "id"),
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

impl backbone_orm::EntityRepoMeta for SalesOrder {
    fn column_types() -> std::collections::HashMap<String, String> {
        let mut m = std::collections::HashMap::new();
        m.insert("id".to_string(), "uuid".to_string());
        m.insert("quotation_id".to_string(), "uuid".to_string());
        m.insert("delivery_carrier_id".to_string(), "uuid".to_string());
        m.insert("branch_id".to_string(), "uuid".to_string());
        m.insert("customer_id".to_string(), "uuid".to_string());
        m.insert("status".to_string(), "sales_order_status".to_string());
        m.insert("order_date".to_string(), "date".to_string());
        m.insert("delivery_date".to_string(), "date".to_string());
        m
    }
    fn search_fields() -> &'static [&'static str] {
        &["order_number", "currency"]
    }
    fn relations() -> &'static [(&'static str, &'static str, &'static str)] {
        &[
            ("quotation", "quotations", "quotationId"),
            ("deliveryCarrier", "delivery_carriers", "deliveryCarrierId"),
        ]
    }
}

/// Builder for the `SalesOrder` entity
///
/// Provides a fluent API for constructing `SalesOrder` instances.
/// System fields (`id`, `metadata`, timestamps) are auto-initialized.
#[derive(Debug, Clone, Default)]
pub struct SalesOrderBuilder {
    order_number: Option<String>,
    quotation_id: Option<Uuid>,
    delivery_carrier_id: Option<Uuid>,
    tracking_ref: Option<String>,
    branch_id: Option<Uuid>,
    customer_id: Option<Uuid>,
    status: Option<SalesOrderStatus>,
    order_date: Option<NaiveDate>,
    delivery_date: Option<NaiveDate>,
    currency: Option<String>,
    subtotal: Option<Decimal>,
    tax_rate: Option<Decimal>,
    tax_amount: Option<Decimal>,
    total: Option<Decimal>,
    notes: Option<String>,
}

impl SalesOrderBuilder {
    /// Set the `order_number` field (required)
    #[must_use]
    pub fn order_number(mut self, value: String) -> Self {
        self.order_number = Some(value);
        self
    }

    /// Set the `quotation_id` field (optional)
    #[must_use]
    pub fn quotation_id(mut self, value: Uuid) -> Self {
        self.quotation_id = Some(value);
        self
    }

    /// Set the `delivery_carrier_id` field (optional)
    #[must_use]
    pub fn delivery_carrier_id(mut self, value: Uuid) -> Self {
        self.delivery_carrier_id = Some(value);
        self
    }

    /// Set the `tracking_ref` field (optional)
    #[must_use]
    pub fn tracking_ref(mut self, value: String) -> Self {
        self.tracking_ref = Some(value);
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

    /// Set the `status` field (default: `SalesOrderStatus::default()`)
    #[must_use]
    pub fn status(mut self, value: SalesOrderStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Set the `order_date` field (required)
    #[must_use]
    pub fn order_date(mut self, value: NaiveDate) -> Self {
        self.order_date = Some(value);
        self
    }

    /// Set the `delivery_date` field (optional)
    #[must_use]
    pub fn delivery_date(mut self, value: NaiveDate) -> Self {
        self.delivery_date = Some(value);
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

    /// Build the `SalesOrder` entity
    ///
    /// # Errors
    ///
    /// Returns `Err` if any required field without a default is missing.
    pub fn build(self) -> Result<SalesOrder, String> {
        let order_number = self
            .order_number
            .ok_or_else(|| "order_number is required".to_string())?;
        let customer_id = self
            .customer_id
            .ok_or_else(|| "customer_id is required".to_string())?;
        let order_date = self
            .order_date
            .ok_or_else(|| "order_date is required".to_string())?;

        Ok(SalesOrder {
            id: Uuid::new_v4(),
            order_number,
            quotation_id: self.quotation_id,
            delivery_carrier_id: self.delivery_carrier_id,
            tracking_ref: self.tracking_ref,
            branch_id: self.branch_id,
            customer_id,
            status: self.status.unwrap_or_default(),
            order_date,
            delivery_date: self.delivery_date,
            currency: self.currency.unwrap_or("IDR".to_string()),
            subtotal: self.subtotal.unwrap_or(Decimal::from(0)),
            tax_rate: self.tax_rate.unwrap_or(Decimal::from(0)),
            tax_amount: self.tax_amount.unwrap_or(Decimal::from(0)),
            total: self.total.unwrap_or(Decimal::from(0)),
            notes: self.notes,
            metadata: AuditMetadata::default(),
        })
    }
}
