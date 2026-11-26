use std::collections::HashMap;

use loco_rs::prelude::*;

use super::PartnerDetails;
use crate::models::{
    _entities::business_partners::Model, partner_bank_accounts, partner_categories,
    partner_contacts,
};

impl Model {
    /// Adds the category name, contacts and bank accounts to `partners`, all of
    /// `tenant_id`, keeping their order. One query per table, whatever the
    /// number of partners.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn with_details<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        partners: Vec<Self>,
    ) -> ModelResult<Vec<PartnerDetails>> {
        let ids: Vec<Uuid> = partners.iter().map(|partner| partner.id).collect();
        let category_ids = partners
            .iter()
            .filter_map(|partner| partner.category_id)
            .collect();
        let names: HashMap<Uuid, String> =
            partner_categories::Model::find_many_in_tenant(db, tenant_id, category_ids)
                .await?
                .into_iter()
                .map(|category| (category.id, category.name))
                .collect();
        let mut contacts: HashMap<Uuid, Vec<partner_contacts::Model>> = HashMap::new();
        for contact in
            partner_contacts::Model::list_for_partners(db, tenant_id, ids.clone()).await?
        {
            contacts
                .entry(contact.business_partner_id)
                .or_default()
                .push(contact);
        }
        let mut accounts: HashMap<Uuid, Vec<partner_bank_accounts::Model>> = HashMap::new();
        for account in partner_bank_accounts::Model::list_for_partners(db, tenant_id, ids).await? {
            accounts
                .entry(account.business_partner_id)
                .or_default()
                .push(account);
        }
        Ok(partners
            .into_iter()
            .map(|partner| PartnerDetails {
                category_name: partner.category_id.and_then(|id| names.get(&id).cloned()),
                contacts: contacts.remove(&partner.id).unwrap_or_default(),
                bank_accounts: accounts.remove(&partner.id).unwrap_or_default(),
                partner,
            })
            .collect())
    }
}
