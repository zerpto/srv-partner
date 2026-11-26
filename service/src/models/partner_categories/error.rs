/// Why a change to a partner category was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum CategoryError {
    /// Another category of the same kind in the tenant already has the name.
    NameTaken,
    /// A customer or vendor, archived or not, is in the category.
    InUse,
}
