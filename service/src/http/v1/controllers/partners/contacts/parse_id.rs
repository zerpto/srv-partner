use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, problem::Problem};

use super::super::{partner_problem::partner_problem, Resource};
use crate::{http::ids::CONTACT, models::business_partners::PartnerError};

/// The id a `{contact_id}` names; anything else names no contact (`404`).
pub(super) fn parse_id(resource: Resource, id: &str) -> Result<Uuid, Problem> {
    ApiIds::new(CONTACT)
        .parse(id)
        .ok_or_else(|| partner_problem(resource, &PartnerError::ContactNotFound))
}
