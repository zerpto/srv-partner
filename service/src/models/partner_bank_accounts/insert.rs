use loco_rs::prelude::*;

use super::BankAccountInput;
use crate::models::_entities::partner_bank_accounts::{ActiveModel, Model};

impl Model {
    /// Stores one bank account. The caller holds the transaction and has checked
    /// the vendor's limit and primary account.
    pub(crate) async fn insert_for<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        partner_id: Uuid,
        input: BankAccountInput,
    ) -> ModelResult<Self> {
        Ok(ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            business_partner_id: ActiveValue::set(partner_id),
            bank_name: ActiveValue::set(input.bank_name),
            account_number: ActiveValue::set(input.account_number),
            account_holder: ActiveValue::set(input.account_holder),
            is_primary: ActiveValue::set(input.primary),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }
}
