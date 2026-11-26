/// Why a business partner was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum PartnerError {
    /// Another partner of the same kind in the tenant already uses the code.
    CodeTaken,
    /// The tenant has no such category for this kind of partner.
    UnknownCategory,
    TooManyContacts,
    MultiplePrimaryContacts,
    ContactNotFound,
    TooManyBankAccounts,
    MultiplePrimaryBankAccounts,
    BankAccountNotFound,
    /// Only an archived partner can be restored.
    NotArchived,
}
