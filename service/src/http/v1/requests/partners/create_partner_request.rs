use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::helpers::{non_blank, parse_amount};

use super::{
    check_account_id::check_account_id, check_category_id::check_category_id,
    check_credit_limit::check_credit_limit, check_email::check_email, check_phone::check_phone,
    check_salesperson_id::check_salesperson_id, check_tax_id::check_tax_id,
    check_tax_rate_id::check_tax_rate_id, parse_optional_id::parse_optional_id, BankAccountRequest,
    ContactRequest,
};
use crate::{
    http::{
        ids::{ACCOUNT, CATEGORY, TAX_RATE, USER},
        v1::requests::address::AddressRequest,
    },
    models::{
        address::{Address, AddressInput},
        business_partners::{NewPartner, PartnerKind, DEFAULT_PAYMENT_TERMS_DAYS},
    },
};

/// `POST /v1/partner/customers` and `POST /v1/partner/vendors`.
///
/// (`CustomerInput` and `VendorInput` in the API contract).
///
/// Ported from the monolith's `CreatePartnerRequest`, with its rules as field validators. A field
/// of the other kind is checked for shape and then ignored.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreatePartnerRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::code"))]
    pub code: String,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
    #[validate(custom(function = "check_email"))]
    #[serde(default)]
    pub email: Option<String>,
    #[validate(custom(function = "check_phone"))]
    #[serde(default)]
    pub phone: Option<String>,
    /// NPWP.
    #[validate(custom(function = "check_tax_id"))]
    #[serde(default)]
    pub tax_id: Option<String>,
    #[validate(nested)]
    #[serde(default)]
    pub address: Option<AddressRequest>,
    /// Defaults to 30.
    #[validate(range(
        min = 0,
        code = "invalid_payment_terms_days",
        message = "Payment terms are 0 days or more."
    ))]
    #[serde(default)]
    pub payment_terms_days: Option<i32>,
    #[validate(custom(function = "check_category_id"))]
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    /// Defaults to false.
    #[serde(default)]
    pub vat_registered: Option<bool>,
    #[serde(default)]
    pub notes: Option<String>,
    #[validate(custom(function = "check_credit_limit"))]
    #[serde(default)]
    pub credit_limit: Option<String>,
    #[validate(nested)]
    #[serde(default)]
    pub contacts: Option<Vec<ContactRequest>>,
    /// Customers only.
    #[validate(custom(function = "check_salesperson_id"))]
    #[serde(default)]
    pub salesperson_id: Option<String>,
    /// Vendors only, as are the fields below.
    #[serde(default)]
    pub nib: Option<String>,
    #[serde(default)]
    pub delivery_terms: Option<String>,
    #[validate(range(
        min = 0,
        code = "invalid_lead_time_days",
        message = "Lead time is 0 days or more."
    ))]
    #[serde(default)]
    pub lead_time_days: Option<i32>,
    #[validate(custom(function = "check_tax_rate_id"))]
    #[serde(default)]
    pub withholding_tax_rate_id: Option<String>,
    #[validate(custom(function = "check_account_id"))]
    #[serde(default)]
    pub default_expense_account_id: Option<String>,
    #[validate(custom(function = "check_account_id"))]
    #[serde(default)]
    pub default_payable_account_id: Option<String>,
    #[validate(nested)]
    #[serde(default)]
    pub bank_accounts: Option<Vec<BankAccountRequest>>,
}

impl CreatePartnerRequest {
    /// The code as it will be stored.
    #[must_use]
    pub fn trimmed_code(&self) -> &str {
        self.code.trim()
    }

    /// Whether the body gives a credit limit, which needs its own permission.
    #[must_use]
    pub const fn sets_credit_limit(&self) -> bool {
        self.credit_limit.is_some()
    }

    /// Whether the body lists bank accounts, which needs their own permission
    /// on a vendor.
    #[must_use]
    pub fn sets_bank_accounts(&self) -> bool {
        self.bank_accounts
            .as_ref()
            .is_some_and(|accounts| !accounts.is_empty())
    }

    /// The address as typed, to be checked by reference-data before it is saved.
    #[must_use]
    pub fn address_input(&self) -> Option<AddressInput> {
        self.address.clone().map(AddressRequest::into_domain)
    }

    /// Trims the checked body into a partner of `kind`.
    ///
    /// `address` is the one reference-data resolved from [`address_input`](Self::address_input). A
    /// blank text is read as none, and an email is stored in lowercase.
    #[must_use]
    pub fn into_domain(self, kind: PartnerKind, address: Option<Address>) -> NewPartner {
        let partner = NewPartner {
            code: self.code.trim().to_string(),
            name: self.name.trim().to_string(),
            email: non_blank(self.email).map(|email| email.to_lowercase()),
            phone: non_blank(self.phone),
            tax_id: non_blank(self.tax_id),
            address,
            payment_terms_days: self
                .payment_terms_days
                .unwrap_or(DEFAULT_PAYMENT_TERMS_DAYS),
            category_id: parse_optional_id(self.category_id.as_deref(), CATEGORY),
            website: non_blank(self.website),
            vat_registered: self.vat_registered.unwrap_or(false),
            notes: non_blank(self.notes),
            credit_limit: self.credit_limit.as_deref().and_then(parse_amount),
            contacts: self
                .contacts
                .unwrap_or_default()
                .into_iter()
                .map(ContactRequest::into_domain)
                .collect(),
            ..NewPartner::default()
        };
        match kind {
            PartnerKind::Customer => NewPartner {
                salesperson_id: parse_optional_id(self.salesperson_id.as_deref(), USER),
                ..partner
            },
            PartnerKind::Vendor => NewPartner {
                nib: non_blank(self.nib),
                delivery_terms: non_blank(self.delivery_terms),
                lead_time_days: self.lead_time_days,
                withholding_tax_rate_id: parse_optional_id(
                    self.withholding_tax_rate_id.as_deref(),
                    TAX_RATE,
                ),
                default_expense_account_id: parse_optional_id(
                    self.default_expense_account_id.as_deref(),
                    ACCOUNT,
                ),
                default_payable_account_id: parse_optional_id(
                    self.default_payable_account_id.as_deref(),
                    ACCOUNT,
                ),
                bank_accounts: self
                    .bank_accounts
                    .unwrap_or_default()
                    .into_iter()
                    .map(BankAccountRequest::into_domain)
                    .collect(),
                ..partner
            },
        }
    }
}
