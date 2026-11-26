use super::ContactRole;

/// A contact to add, already checked for shape.
#[derive(Debug, Default, Clone)]
pub struct ContactInput {
    pub name: String,
    pub role: ContactRole,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub primary: bool,
}
