use zerpto_core::http::problem::Problem;

use super::Resource;
use crate::models::business_partners::PartnerError;

/// How the API answers a refusal by the model.
#[must_use]
pub fn partner_problem(resource: Resource, err: &PartnerError) -> Problem {
    let noun = resource.noun;
    match err {
        PartnerError::CodeTaken => Problem::conflict(
            "code_taken",
            format!("Another {noun} in this tenant already uses this code."),
        )
        .field("code"),
        PartnerError::UnknownCategory => Problem::unprocessable(
            "unknown_category",
            format!("There is no such {noun} category."),
        )
        .field("category_id"),
        PartnerError::TooManyContacts => {
            Problem::unprocessable("too_many_contacts", "At most 50 contacts are allowed.")
                .field("contacts")
        }
        PartnerError::MultiplePrimaryContacts => Problem::unprocessable(
            "multiple_primary_contacts",
            "Only one contact can be the primary one.",
        )
        .field("contacts"),
        PartnerError::ContactNotFound => {
            Problem::not_found_with("contact_not_found", "No such contact.")
        }
        PartnerError::TooManyBankAccounts => Problem::unprocessable(
            "too_many_bank_accounts",
            "At most 20 bank accounts are allowed.",
        )
        .field("bank_accounts"),
        PartnerError::MultiplePrimaryBankAccounts => Problem::unprocessable(
            "multiple_primary_bank_accounts",
            "Only one bank account can be the primary one.",
        )
        .field("bank_accounts"),
        PartnerError::BankAccountNotFound => {
            Problem::not_found_with("bank_account_not_found", "No such bank account.")
        }
        PartnerError::NotArchived => Problem::conflict(
            resource.not_archived,
            format!("This {noun} is not archived."),
        ),
    }
}
