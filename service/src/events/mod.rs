//! What this service publishes and consumes. The outbox and the relay are in
//! `zerpto_core::events`.
//!
//! It publishes `customer.created|updated|archived|restored` and
//! `vendor.created|updated|archived|restored` on its own stream `PARTNER`, subjects
//! `zerpto.partner.<entity>.<event>`; the payloads are the schemas in
//! `contract.event/events/partner/`.
//!
//! It also publishes `contact.changed` (a contact of a customer or vendor was added, changed or
//! removed) and `bank_account.changed` (the same for a vendor's bank account), carrying ids only.
//!
//! It consumes IAM's `extension.enabled` (stream `IAM`, durable `partner-extension-enabled`) and
//! seeds the default partner categories for the tenant.

pub mod child_change;
mod extension_enabled;
mod extension_enabled_handler;
pub mod partner_data;
pub mod partner_event;
pub mod publish;
pub mod publish_bank_account_changed;
pub mod publish_contact_changed;
pub mod subscriptions;

pub use extension_enabled::ExtensionEnabled;
pub use extension_enabled_handler::ExtensionEnabledHandler;
