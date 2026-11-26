use crate::models::business_partners::PartnerKind;

/// What differs between customers and vendors.
#[derive(Debug, Clone, Copy)]
pub struct Resource {
    pub kind: PartnerKind,
    /// Singular, for messages: `customer`.
    pub noun: &'static str,
    /// The scope of an `Idempotency-Key`.
    pub scope: &'static str,
    /// Permissions that allow reading (either one).
    pub read: &'static [&'static str],
    /// Permissions that allow changing.
    pub manage: &'static [&'static str],
    /// The error when open invoices or bills block archiving, and its message.
    pub open_documents: (&'static str, &'static str),
    /// The error code when restoring one that is not archived.
    pub not_archived: &'static str,
}
