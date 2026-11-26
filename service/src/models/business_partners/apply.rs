use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::{check_category::category_fits, PartnerChanges, PartnerError, PartnerKind};
use crate::{
    events::{partner_event::PartnerEvent, publish::publish},
    models::_entities::business_partners::{ActiveModel, Entity, Model},
};

/// Puts the changed columns on `partner`.
fn set_columns(partner: &mut ActiveModel, changes: PartnerChanges) {
    partner.updated_by = ActiveValue::set(changes.actor_id);
    if let Some(address) = changes.address {
        partner.set_address(address);
    }
    if let Some(code) = changes.code {
        partner.code = ActiveValue::set(code);
    }
    if let Some(name) = changes.name {
        partner.name = ActiveValue::set(name);
    }
    if let Some(email) = changes.email.into_change() {
        partner.email = ActiveValue::set(email);
    }
    if let Some(phone) = changes.phone.into_change() {
        partner.phone = ActiveValue::set(phone);
    }
    if let Some(tax_id) = changes.tax_id.into_change() {
        partner.tax_id = ActiveValue::set(tax_id);
    }
    if let Some(days) = changes.payment_terms_days {
        partner.payment_terms_days = ActiveValue::set(days);
    }
    if let Some(category_id) = changes.category_id.into_change() {
        partner.category_id = ActiveValue::set(category_id);
    }
    if let Some(website) = changes.website.into_change() {
        partner.website = ActiveValue::set(website);
    }
    if let Some(vat_registered) = changes.vat_registered {
        partner.vat_registered = ActiveValue::set(vat_registered);
    }
    if let Some(notes) = changes.notes.into_change() {
        partner.notes = ActiveValue::set(notes);
    }
    if let Some(credit_limit) = changes.credit_limit.into_change() {
        partner.credit_limit = ActiveValue::set(credit_limit);
    }
    if let Some(salesperson_id) = changes.salesperson_id.into_change() {
        partner.salesperson_id = ActiveValue::set(salesperson_id);
    }
    if let Some(nib) = changes.nib.into_change() {
        partner.nib = ActiveValue::set(nib);
    }
    if let Some(delivery_terms) = changes.delivery_terms.into_change() {
        partner.delivery_terms = ActiveValue::set(delivery_terms);
    }
    if let Some(days) = changes.lead_time_days.into_change() {
        partner.lead_time_days = ActiveValue::set(days);
    }
    if let Some(id) = changes.withholding_tax_rate_id.into_change() {
        partner.withholding_tax_rate_id = ActiveValue::set(id);
    }
    if let Some(id) = changes.default_expense_account_id.into_change() {
        partner.default_expense_account_id = ActiveValue::set(id);
    }
    if let Some(id) = changes.default_payable_account_id.into_change() {
        partner.default_payable_account_id = ActiveValue::set(id);
    }
}

impl Model {
    /// Applies `changes` and, when something really changed, records the
    /// `updated` event with the names of the changed fields, in one transaction.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: PartnerChanges,
    ) -> ModelResult<std::result::Result<Self, PartnerError>> {
        let txn = db.begin().await?;
        let before = Entity::find_by_id(self.id)
            .lock_exclusive()
            .one(&txn)
            .await?
            .unwrap_or(self);

        if let Some(Some(category_id)) = changes.category_id.clone().into_change() {
            let kind = PartnerKind::parse(&before.kind).unwrap_or(PartnerKind::Customer);
            if !category_fits(&txn, before.tenant_id, kind, category_id).await? {
                return Ok(Err(PartnerError::UnknownCategory));
            }
        }
        let mut partner = before.clone().into_active_model();
        set_columns(&mut partner, changes);
        match partner.update(&txn).await {
            Ok(after) => {
                let fields = Self::changed_fields(&before, &after);
                if !fields.is_empty() {
                    publish(&txn, &after, PartnerEvent::Updated, Some(&fields)).await?;
                }
                txn.commit().await?;
                Ok(Ok(after))
            }
            Err(err) => match err.sql_err() {
                Some(SqlErr::UniqueConstraintViolation(_)) => Ok(Err(PartnerError::CodeTaken)),
                Some(SqlErr::ForeignKeyConstraintViolation(_)) => {
                    Ok(Err(PartnerError::UnknownCategory))
                }
                _ => Err(err.into()),
            },
        }
    }
}
