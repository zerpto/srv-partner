use crate::models::_entities::business_partners::Model;

/// Whether two partners have the same address columns.
fn same_address(before: &Model, after: &Model) -> bool {
    before.region_id == after.region_id
        && before.line1 == after.line1
        && before.line2 == after.line2
        && before.country == after.country
        && before.province == after.province
        && before.district == after.district
        && before.sub_district == after.sub_district
        && before.village == after.village
        && before.postal_code == after.postal_code
}

impl Model {
    /// The names of the fields that differ between `before` and `after`, as the `changed_fields` of
    /// a `*.updated` event: the API names of the columns.
    ///
    /// Contacts and bank accounts are rows of their own, with events of their own changes.
    #[must_use]
    pub fn changed_fields(before: &Self, after: &Self) -> Vec<&'static str> {
        let checks = [
            ("code", before.code != after.code),
            ("name", before.name != after.name),
            ("email", before.email != after.email),
            ("phone", before.phone != after.phone),
            ("tax_id", before.tax_id != after.tax_id),
            (
                "payment_terms_days",
                before.payment_terms_days != after.payment_terms_days,
            ),
            ("address", !same_address(before, after)),
            ("category_id", before.category_id != after.category_id),
            ("website", before.website != after.website),
            (
                "vat_registered",
                before.vat_registered != after.vat_registered,
            ),
            ("notes", before.notes != after.notes),
            ("credit_limit", before.credit_limit != after.credit_limit),
            (
                "salesperson_id",
                before.salesperson_id != after.salesperson_id,
            ),
            ("nib", before.nib != after.nib),
            (
                "delivery_terms",
                before.delivery_terms != after.delivery_terms,
            ),
            (
                "lead_time_days",
                before.lead_time_days != after.lead_time_days,
            ),
            (
                "withholding_tax_rate_id",
                before.withholding_tax_rate_id != after.withholding_tax_rate_id,
            ),
            (
                "default_expense_account_id",
                before.default_expense_account_id != after.default_expense_account_id,
            ),
            (
                "default_payable_account_id",
                before.default_payable_account_id != after.default_payable_account_id,
            ),
        ];
        checks
            .into_iter()
            .filter_map(|(name, changed)| changed.then_some(name))
            .collect()
    }
}
