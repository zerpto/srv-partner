//! The permission keys `manifest.yaml` declares for partner categories
//! (`partner.categories.read|manage`, prefixed with `zerpto.`).

/// Permissions that allow reading (either one).
pub(super) const READ: &[&str] = &[
    "zerpto.partner.categories.read",
    "zerpto.partner.categories.manage",
];
/// Permissions that allow changing.
pub(super) const MANAGE: &[&str] = &["zerpto.partner.categories.manage"];
