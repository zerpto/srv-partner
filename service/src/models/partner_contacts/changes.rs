use zerpto_core::http::nullable::Nullable;

use super::ContactRole;
use crate::models::_entities::partner_contacts::Model;

/// A change to a contact. Only what is present changes; `Nullable::Null`
/// clears a value.
#[derive(Debug, Default, Clone)]
pub struct ContactChanges {
    pub name: Option<String>,
    pub role: Option<ContactRole>,
    pub email: Nullable<String>,
    pub phone: Nullable<String>,
    pub primary: Option<bool>,
}

impl ContactChanges {
    /// Whether applying them would change `contact`.
    pub(super) fn differ_from(&self, contact: &Model) -> bool {
        self.name.as_ref().is_some_and(|name| *name != contact.name)
            || self.role.is_some_and(|role| role.as_str() != contact.role)
            || self
                .email
                .clone()
                .into_change()
                .is_some_and(|email| email != contact.email)
            || self
                .phone
                .clone()
                .into_change()
                .is_some_and(|phone| phone != contact.phone)
            || self
                .primary
                .is_some_and(|primary| primary != contact.is_primary)
    }
}
