use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::nullable::Nullable;

use super::{
    check_contact_role::check_contact_role, check_nullable_email::check_nullable_email,
    check_nullable_phone::check_nullable_phone, check_required_text::check_required_text,
    clean_nullable::clean_nullable,
};
use crate::models::partner_contacts::{ContactChanges, ContactRole};

/// `PATCH .../{id}/contacts/{contact_id}` (`PartnerContactUpdate`): only the
/// fields sent change.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateContactRequest {
    #[validate(custom(function = "check_required_text"))]
    #[serde(default)]
    pub name: Option<String>,
    #[validate(custom(function = "check_contact_role"))]
    #[serde(default)]
    pub role: Option<String>,
    #[validate(custom(function = "check_nullable_email"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub email: Nullable<String>,
    #[validate(custom(function = "check_nullable_phone"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub phone: Nullable<String>,
    #[serde(default)]
    pub primary: Option<bool>,
}

impl UpdateContactRequest {
    /// Trims the checked body.
    #[must_use]
    pub fn into_domain(self) -> ContactChanges {
        ContactChanges {
            name: self.name.map(|name| name.trim().to_string()),
            role: self.role.as_deref().and_then(ContactRole::parse),
            email: clean_nullable(self.email, true),
            phone: clean_nullable(self.phone, false),
            primary: self.primary,
        }
    }
}
