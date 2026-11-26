use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::{
    check_category::category_fits, check_lists::check_lists, NewPartner, PartnerError, PartnerKind,
    PartnerStatus,
};
use crate::{
    events::{
        child_change::ChildChange, partner_event::PartnerEvent, publish::publish,
        publish_bank_account_changed::publish_bank_account_changed,
        publish_contact_changed::publish_contact_changed,
    },
    models::{
        _entities::business_partners::{ActiveModel, Model},
        partner_bank_accounts, partner_contacts,
    },
};

impl Model {
    /// Adds an active customer or vendor with its contacts and bank accounts, and records its
    /// `created` event, in one transaction.
    ///
    /// The unique index on `(tenant_id, kind, code)` decides between requests that race for a code.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the partner was refused; the outer error is a
    /// failed query.
    pub async fn create_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        kind: PartnerKind,
        new: NewPartner,
    ) -> ModelResult<std::result::Result<Self, PartnerError>> {
        if let Err(err) = check_lists(&new.contacts, &new.bank_accounts) {
            return Ok(Err(err));
        }
        let txn = db.begin().await?;
        if let Some(category_id) = new.category_id {
            if !category_fits(&txn, tenant_id, kind, category_id).await? {
                return Ok(Err(PartnerError::UnknownCategory));
            }
        }
        let mut partner = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            kind: ActiveValue::set(kind.as_str().to_string()),
            code: ActiveValue::set(new.code),
            name: ActiveValue::set(new.name),
            email: ActiveValue::set(new.email),
            phone: ActiveValue::set(new.phone),
            tax_id: ActiveValue::set(new.tax_id),
            payment_terms_days: ActiveValue::set(new.payment_terms_days),
            status: ActiveValue::set(PartnerStatus::Active.as_str().to_string()),
            category_id: ActiveValue::set(new.category_id),
            website: ActiveValue::set(new.website),
            vat_registered: ActiveValue::set(new.vat_registered),
            notes: ActiveValue::set(new.notes),
            credit_limit: ActiveValue::set(new.credit_limit),
            salesperson_id: ActiveValue::set(new.salesperson_id),
            nib: ActiveValue::set(new.nib),
            delivery_terms: ActiveValue::set(new.delivery_terms),
            lead_time_days: ActiveValue::set(new.lead_time_days),
            withholding_tax_rate_id: ActiveValue::set(new.withholding_tax_rate_id),
            default_expense_account_id: ActiveValue::set(new.default_expense_account_id),
            default_payable_account_id: ActiveValue::set(new.default_payable_account_id),
            created_by: ActiveValue::set(new.actor_id),
            updated_by: ActiveValue::set(new.actor_id),
            ..Default::default()
        };
        if let Some(address) = new.address {
            partner.set_address(address);
        }
        let partner = match partner.insert(&txn).await {
            Ok(partner) => partner,
            // The transaction is dropped, which rolls it back.
            Err(err) => {
                return match err.sql_err() {
                    Some(SqlErr::UniqueConstraintViolation(_)) => Ok(Err(PartnerError::CodeTaken)),
                    // The category was deleted since it was checked.
                    Some(SqlErr::ForeignKeyConstraintViolation(_)) => {
                        Ok(Err(PartnerError::UnknownCategory))
                    }
                    _ => Err(err.into()),
                };
            }
        };
        for contact in new.contacts {
            let added =
                partner_contacts::Model::insert_for(&txn, tenant_id, partner.id, contact).await?;
            publish_contact_changed(&txn, &partner, added.id, ChildChange::Added, new.actor_id)
                .await?;
        }
        for account in new.bank_accounts {
            let added =
                partner_bank_accounts::Model::insert_for(&txn, tenant_id, partner.id, account)
                    .await?;
            publish_bank_account_changed(
                &txn,
                &partner,
                added.id,
                ChildChange::Added,
                new.actor_id,
            )
            .await?;
        }
        publish(&txn, &partner, PartnerEvent::Created, None).await?;
        txn.commit().await?;
        Ok(Ok(partner))
    }
}
