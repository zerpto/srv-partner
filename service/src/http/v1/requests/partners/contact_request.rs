use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::helpers::non_blank;

use super::{
    check_contact_role::check_contact_role, check_email::check_email, check_phone::check_phone,
    check_required_text::check_required_text,
};
use crate::models::partner_contacts::{ContactInput, ContactRole};

/// A contact to add (`PartnerContactInput`): an entry of `contacts` on a new
/// partner, or the body of `POST .../{id}/contacts`.
#[derive(Debug, Clone, Deserialize, Serialize, Validate, TS)]
pub struct ContactRequest {
    #[validate(custom(function = "check_required_text"))]
    pub name: String,
    /// Defaults to `other`.
    #[validate(custom(function = "check_contact_role"))]
    #[serde(default)]
    pub role: Option<String>,
    #[validate(custom(function = "check_email"))]
    #[serde(default)]
    pub email: Option<String>,
    #[validate(custom(function = "check_phone"))]
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub primary: bool,
}

impl ContactRequest {
    /// Trims the checked entry; an email is stored in lowercase.
    #[must_use]
    pub fn into_domain(self) -> ContactInput {
        ContactInput {
            name: self.name.trim().to_string(),
            role: self
                .role
                .as_deref()
                .and_then(ContactRole::parse)
                .unwrap_or_default(),
            email: non_blank(self.email).map(|email| email.to_lowercase()),
            phone: non_blank(self.phone),
            primary: self.primary,
        }
    }
}
