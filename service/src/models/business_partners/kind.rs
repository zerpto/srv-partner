use crate::http::ids;

/// What a business partner is to the tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartnerKind {
    /// Someone the tenant sells to.
    Customer,
    /// A supplier the tenant buys from.
    Vendor,
}

impl PartnerKind {
    /// The value stored in the `kind` column, and the entity name in event
    /// subjects (`zerpto.partner.<kind>.<event>`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Vendor => "vendor",
        }
    }

    /// Prefix of the API id: `cus-<uuid>` or `vnd-<uuid>`.
    #[must_use]
    pub const fn id_prefix(self) -> &'static str {
        match self {
            Self::Customer => ids::CUSTOMER,
            Self::Vendor => ids::VENDOR,
        }
    }

    /// The kind `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Customer, Self::Vendor]
            .into_iter()
            .find(|kind| kind.as_str() == value)
    }
}
