use crate::models::_entities::partner_bank_accounts::Model;

/// A change to a bank account. Only what is present changes.
#[derive(Debug, Default, Clone)]
pub struct BankAccountChanges {
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub account_holder: Option<String>,
    pub primary: Option<bool>,
}

impl BankAccountChanges {
    /// Whether applying them would change `account`.
    pub(super) fn differ_from(&self, account: &Model) -> bool {
        let differs =
            |new: &Option<String>, old: &str| new.as_deref().is_some_and(|new| new != old);
        differs(&self.bank_name, &account.bank_name)
            || differs(&self.account_number, &account.account_number)
            || differs(&self.account_holder, &account.account_holder)
            || self
                .primary
                .is_some_and(|primary| primary != account.is_primary)
    }
}
