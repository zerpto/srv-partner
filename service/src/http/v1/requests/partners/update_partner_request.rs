use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::parse_amount, http::nullable::Nullable};

use super::{
    check_nullable_account_id::check_nullable_account_id,
    check_nullable_category_id::check_nullable_category_id,
    check_nullable_credit_limit::check_nullable_credit_limit,
    check_nullable_email::check_nullable_email,
    check_nullable_lead_time_days::check_nullable_lead_time_days,
    check_nullable_phone::check_nullable_phone,
    check_nullable_salesperson_id::check_nullable_salesperson_id,
    check_nullable_tax_id::check_nullable_tax_id,
    check_nullable_tax_rate_id::check_nullable_tax_rate_id, clean_nullable::clean_nullable,
    parse_nullable_id::parse_nullable_id,
};
use crate::{
    http::{
        ids::{ACCOUNT, CATEGORY, TAX_RATE, USER},
        v1::requests::address::AddressRequest,
    },
    models::{
        address::{Address, AddressInput},
        business_partners::{PartnerChanges, PartnerKind},
    },
};

/// The amount of a checked `credit_limit`.
fn amount(value: &Nullable<String>) -> Nullable<Decimal> {
    match value {
        Nullable::Missing => Nullable::Missing,
        Nullable::Null => Nullable::Null,
        Nullable::Value(text) => parse_amount(text).map_or(Nullable::Missing, Nullable::Value),
    }
}

/// `PATCH /v1/partner/customers/{id}` and `PATCH /v1/partner/vendors/{id}`.
///
/// (`CustomerUpdate` and `VendorUpdate`): only the fields sent change.
///
/// A nullable field is cleared by sending `null`; a new `address` replaces the whole old one.
///
/// `contacts` and `bank_accounts` are not changed here, and a `status` in the body is ignored:
/// archive with `DELETE`, bring back with `restore`. A field of the other kind is checked for shape
/// and then ignored.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdatePartnerRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::code"))]
    #[serde(default)]
    pub code: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    #[serde(default)]
    pub name: Option<String>,
    #[validate(custom(function = "check_nullable_email"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub email: Nullable<String>,
    #[validate(custom(function = "check_nullable_phone"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub phone: Nullable<String>,
    /// NPWP.
    #[validate(custom(function = "check_nullable_tax_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub tax_id: Nullable<String>,
    #[validate(nested)]
    #[serde(default)]
    pub address: Option<AddressRequest>,
    #[validate(range(
        min = 0,
        code = "invalid_payment_terms_days",
        message = "Payment terms are 0 days or more."
    ))]
    #[serde(default)]
    pub payment_terms_days: Option<i32>,
    #[validate(custom(function = "check_nullable_category_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub category_id: Nullable<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub website: Nullable<String>,
    #[serde(default)]
    pub vat_registered: Option<bool>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub notes: Nullable<String>,
    #[validate(custom(function = "check_nullable_credit_limit"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub credit_limit: Nullable<String>,
    /// Customers only.
    #[validate(custom(function = "check_nullable_salesperson_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub salesperson_id: Nullable<String>,
    /// Vendors only, as are the fields below.
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub nib: Nullable<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub delivery_terms: Nullable<String>,
    #[validate(custom(function = "check_nullable_lead_time_days"))]
    #[serde(default)]
    #[ts(optional, type = "number | null")]
    pub lead_time_days: Nullable<i32>,
    #[validate(custom(function = "check_nullable_tax_rate_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub withholding_tax_rate_id: Nullable<String>,
    #[validate(custom(function = "check_nullable_account_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub default_expense_account_id: Nullable<String>,
    #[validate(custom(function = "check_nullable_account_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub default_payable_account_id: Nullable<String>,
}

impl UpdatePartnerRequest {
    /// The new code, trimmed, when one was sent.
    #[must_use]
    pub fn trimmed_code(&self) -> Option<&str> {
        self.code.as_deref().map(str::trim)
    }

    /// Whether the body changes a credit limit of `current`, which needs its own permission.
    ///
    /// A limit sent back unchanged is dropped from the body, so it can never overwrite one set in
    /// the meantime.
    pub fn changes_credit_limit(&mut self, current: Option<Decimal>) -> bool {
        let changes = amount(&self.credit_limit)
            .into_change()
            .is_some_and(|new| new != current);
        if !changes {
            self.credit_limit = Nullable::Missing;
        }
        changes
    }

    /// The address as typed, to be checked by reference-data before it is saved.
    #[must_use]
    pub fn address_input(&self) -> Option<AddressInput> {
        self.address.clone().map(AddressRequest::into_domain)
    }

    /// Trims the checked body into a change to a partner of `kind`. `address`
    /// is the one reference-data resolved from
    /// [`address_input`](Self::address_input).
    #[must_use]
    pub fn into_domain(self, kind: PartnerKind, address: Option<Address>) -> PartnerChanges {
        let changes = PartnerChanges {
            code: self.code.map(|code| code.trim().to_string()),
            name: self.name.map(|name| name.trim().to_string()),
            email: clean_nullable(self.email, true),
            phone: clean_nullable(self.phone, false),
            tax_id: clean_nullable(self.tax_id, false),
            address,
            payment_terms_days: self.payment_terms_days,
            category_id: parse_nullable_id(self.category_id, CATEGORY),
            website: clean_nullable(self.website, false),
            vat_registered: self.vat_registered,
            notes: clean_nullable(self.notes, false),
            credit_limit: amount(&self.credit_limit),
            ..PartnerChanges::default()
        };
        match kind {
            PartnerKind::Customer => PartnerChanges {
                salesperson_id: parse_nullable_id(self.salesperson_id, USER),
                ..changes
            },
            PartnerKind::Vendor => PartnerChanges {
                nib: clean_nullable(self.nib, false),
                delivery_terms: clean_nullable(self.delivery_terms, false),
                lead_time_days: self.lead_time_days,
                withholding_tax_rate_id: parse_nullable_id(self.withholding_tax_rate_id, TAX_RATE),
                default_expense_account_id: parse_nullable_id(
                    self.default_expense_account_id,
                    ACCOUNT,
                ),
                default_payable_account_id: parse_nullable_id(
                    self.default_payable_account_id,
                    ACCOUNT,
                ),
                ..changes
            },
        }
    }
}
