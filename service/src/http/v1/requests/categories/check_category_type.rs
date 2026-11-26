use validator::ValidationError;
use zerpto_core::validation::failure;

use crate::models::business_partners::PartnerKind;

pub(super) fn check_category_type(value: &str) -> Result<(), ValidationError> {
    if PartnerKind::parse(value).is_some() {
        Ok(())
    } else {
        Err(failure("invalid_type", "Type must be customer or vendor."))
    }
}
