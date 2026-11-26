use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, problem::Problem};

use super::super::resource::RESOURCE;
use crate::{
    http::{ids::BANK_ACCOUNT, v1::controllers::partners::partner_problem},
    models::business_partners::PartnerError,
};

/// The id a `{bank_account_id}` names; anything else names no account (`404`).
pub(super) fn parse_id(id: &str) -> Result<Uuid, Problem> {
    ApiIds::new(BANK_ACCOUNT)
        .parse(id)
        .ok_or_else(|| partner_problem(RESOURCE, &PartnerError::BankAccountNotFound))
}
