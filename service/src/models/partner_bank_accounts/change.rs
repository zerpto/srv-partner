use loco_rs::prelude::*;

use super::BankAccountChanges;
use crate::{
    events::{
        child_change::ChildChange, publish_bank_account_changed::publish_bank_account_changed,
    },
    models::{
        _entities::partner_bank_accounts::Model,
        business_partners::{self, PartnerError},
    },
};

impl Model {
    /// Changes one of `partner`'s bank accounts and, when something really changed, records the
    /// partner's `updated` event, in one transaction.
    ///
    /// Making it primary takes that from the others.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the partner has no such account; the outer error is a
    /// failed query.
    pub async fn change_on(
        db: &DatabaseConnection,
        partner: &business_partners::Model,
        id: Uuid,
        changes: BankAccountChanges,
        actor_id: Option<Uuid>,
    ) -> ModelResult<std::result::Result<Self, PartnerError>> {
        let txn = db.begin().await?;
        let partner = partner.lock(&txn).await?;
        let Some(account) = Self::find_for_partner(&txn, partner.tenant_id, partner.id, id).await?
        else {
            return Ok(Err(PartnerError::BankAccountNotFound));
        };
        if !changes.differ_from(&account) {
            return Ok(Ok(account));
        }
        if changes.primary == Some(true) && !account.is_primary {
            Self::clear_primary(&txn, partner.tenant_id, partner.id).await?;
        }
        let mut account = account.into_active_model();
        if let Some(bank_name) = changes.bank_name {
            account.bank_name = ActiveValue::set(bank_name);
        }
        if let Some(account_number) = changes.account_number {
            account.account_number = ActiveValue::set(account_number);
        }
        if let Some(account_holder) = changes.account_holder {
            account.account_holder = ActiveValue::set(account_holder);
        }
        if let Some(primary) = changes.primary {
            account.is_primary = ActiveValue::set(primary);
        }
        let account = account.update(&txn).await?;
        publish_bank_account_changed(&txn, &partner, account.id, ChildChange::Updated, actor_id)
            .await?;
        partner
            .record_change(&txn, "bank_accounts", actor_id)
            .await?;
        txn.commit().await?;
        Ok(Ok(account))
    }
}
