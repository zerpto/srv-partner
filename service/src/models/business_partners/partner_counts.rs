/// How many partners of one kind the tenant has, by status.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PartnerCounts {
    pub active: u64,
    pub archived: u64,
}

impl PartnerCounts {
    /// Active and archived together.
    #[must_use]
    pub const fn all(self) -> u64 {
        self.active + self.archived
    }
}
