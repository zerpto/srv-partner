/// What a contact does for the partner.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ContactRole {
    Purchasing,
    Sales,
    Finance,
    Warehouse,
    Delivery,
    Management,
    #[default]
    Other,
}

impl ContactRole {
    /// The value stored in the `role` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Purchasing => "purchasing",
            Self::Sales => "sales",
            Self::Finance => "finance",
            Self::Warehouse => "warehouse",
            Self::Delivery => "delivery",
            Self::Management => "management",
            Self::Other => "other",
        }
    }

    /// The role `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::Purchasing,
            Self::Sales,
            Self::Finance,
            Self::Warehouse,
            Self::Delivery,
            Self::Management,
            Self::Other,
        ]
        .into_iter()
        .find(|role| role.as_str() == value)
    }
}
