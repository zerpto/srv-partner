use zerpto_core::events::consumer::Subscription;

/// The events this service consumes. Empty: partner reacts to no event yet. Add one entry per
/// subscription, for example:
///
/// ```ignore
/// Subscription {
///     stream: "BILLING".to_string(),
///     durable: "partner-invoice-paid".to_string(),
///     filter_subject: "zerpto.billing.invoice.paid".to_string(),
///     handler: std::sync::Arc::new(InvoicePaidHandler),
/// }
/// ```
#[must_use]
#[allow(clippy::missing_const_for_fn)] // gains entries, and so stops being const
pub fn subscriptions() -> Vec<Subscription> {
    Vec::new()
}
