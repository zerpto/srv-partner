/// A bank account to add, already checked for shape.
#[derive(Debug, Default, Clone)]
pub struct BankAccountInput {
    pub bank_name: String,
    pub account_number: String,
    pub account_holder: String,
    pub primary: bool,
}
