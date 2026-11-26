/// What differs between the two resources, for tests that run against both.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub path: &'static str,
    /// API id prefix.
    pub prefix: &'static str,
    /// The prefix of the other kind.
    pub other_prefix: &'static str,
}

pub const CUSTOMERS: Kind = Kind {
    path: "/v1/partner/customers",
    prefix: "cus",
    other_prefix: "vnd",
};

pub const VENDORS: Kind = Kind {
    path: "/v1/partner/vendors",
    prefix: "vnd",
    other_prefix: "cus",
};

pub const ALL: [Kind; 2] = [CUSTOMERS, VENDORS];
