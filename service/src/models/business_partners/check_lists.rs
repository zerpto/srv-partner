use super::PartnerError;
use crate::models::{
    partner_bank_accounts::{BankAccountInput, MAX_BANK_ACCOUNTS},
    partner_contacts::{ContactInput, MAX_CONTACTS},
};

/// The rules of the lists a new partner comes with: their limits, and at most
/// one primary entry in each.
pub(super) fn check_lists(
    contacts: &[ContactInput],
    accounts: &[BankAccountInput],
) -> Result<(), PartnerError> {
    if contacts.len() > MAX_CONTACTS {
        return Err(PartnerError::TooManyContacts);
    }
    if contacts.iter().filter(|contact| contact.primary).count() > 1 {
        return Err(PartnerError::MultiplePrimaryContacts);
    }
    if accounts.len() > MAX_BANK_ACCOUNTS {
        return Err(PartnerError::TooManyBankAccounts);
    }
    if accounts.iter().filter(|account| account.primary).count() > 1 {
        return Err(PartnerError::MultiplePrimaryBankAccounts);
    }
    Ok(())
}
