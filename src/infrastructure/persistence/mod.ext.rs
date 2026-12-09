// This directory's extension (hand-written; ADR-0031). The generated mod.rs (lib.rs for
// src/) pulls it in with include!, so its lines resolve against this directory.

// The hand-owned files of this layer (user_owned in metaphor.codegen.yaml): the generated
// index declares nothing for them, so they are declared here.
mod delivery_carrier_repository;
mod expense_reinvoice_link_repository;
mod quotation_item_repository;
mod quotation_repository;
mod quotation_template_repository;
mod sales_order_item_repository;
mod sales_order_repository;

pub use delivery_carrier_repository::DeliveryCarrierRepository;
pub use expense_reinvoice_link_repository::ExpenseReinvoiceLinkRepository;
pub use quotation_item_repository::QuotationItemRepository;
pub use quotation_repository::QuotationRepository;
pub use quotation_template_repository::QuotationTemplateRepository;
pub use sales_order_item_repository::SalesOrderItemRepository;
pub use sales_order_repository::SalesOrderRepository;

// The hand-written selling SQL's parameter/projection types. Their repositories are declared
// `user_owned` in metaphor.codegen.yaml; these types mirror COLUMNS, not entities.
pub use quotation_repository::{
    AcceptedQuotationRow, NewQuotationRow, QuotationConversionRow, QuotationInvoiceHeaderRow,
    QuotationStatusRow,
};
pub use quotation_item_repository::{
    InvoicePolicyLineRow, NewQuotationItemRow, QuotationLineRow,
};
pub use quotation_template_repository::{NewQuotationTemplateRow, QuotationTemplateRow};
pub use sales_order_repository::{
    CancelRefusalRow, CancelledOrderRow, ConfirmedOrderRow, InvoiceSourceOrderRow,
    InvoiceStatusHeaderRow, NewSalesOrderRow, OrderFulfillmentHeaderRow, OrderStockHeaderRow,
    SalesOrderRefRow,
};
pub use sales_order_item_repository::{
    CostStampLineRow, InvoicePolicyOrderLineRow, LineBillingCapacityRow, LineDeliveryCapacityRow,
    LinePatchRow, MarginLineRow, MarginRollupRow, NewSalesOrderItemRow,
    OrderBillingRemainderRow, OrderDeliveryRemainderRow, OrderLineForInvoiceRow,
    OrderStockLineRow, WatermarkRollupRow,
};
// The carrier master's row type (its insert takes plain parameters — no New* row struct exists).
pub use delivery_carrier_repository::DeliveryCarrierRow;
pub use expense_reinvoice_link_repository::{
    ExpenseReinvoiceLinkRow, NewExpenseReinvoiceLinkRow,
};
