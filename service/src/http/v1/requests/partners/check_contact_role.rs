use validator::ValidationError;
use zerpto_core::validation::failure;

use crate::models::partner_contacts::ContactRole;

/// One of the contact roles of the API contract.
pub(super) fn check_contact_role(value: &str) -> Result<(), ValidationError> {
    if ContactRole::parse(value).is_some() {
        Ok(())
    } else {
        Err(failure("invalid_role", "This is not a contact role."))
    }
}
